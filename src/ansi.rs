//! ANSI escape sequences in container logs. Pure: no terminal, no Docker.
//!
//! Hand-written instead of `ansi-to-tui`: the safety rule is simple to state and to test here (only SGR is
//! interpreted, everything else is dropped) and it needs no extra dependency.
//!
//! A log comes from a container we do not control, so it must never move the cursor, clear the screen, change the
//! window title, etc. Only SGR (`ESC [ ... m`: colors, bold, underline, reset) becomes a style; every other
//! escape sequence (CSI, OSC, DCS, ...) and every other control character is removed, never shown and never
//! forwarded. Truncated sequences are dropped too. The style does not carry from one line to the next.

use ratatui::style::{Color, Modifier, Style};

/// A run of text with one style.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub style: Style,
}

/// A visible character, its style and the byte offset it had in the raw line (so a search over the raw text can
/// be mapped onto what is drawn).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StyledChar {
    pub ch: char,
    pub style: Style,
    pub raw: usize,
}

/// `[ui] color`: `auto` asks the environment, `always` and `never` do not.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorMode {
    #[default]
    Auto,
    Always,
    Never,
}

impl ColorMode {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "auto" => Some(Self::Auto),
            "always" => Some(Self::Always),
            "never" => Some(Self::Never),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Always => "always",
            Self::Never => "never",
        }
    }
}

/// What `auto` looks at: `NO_COLOR`, `TERM` and whether the output is a terminal.
#[derive(Clone, Copy, Debug, Default)]
pub struct ColorEnv<'a> {
    pub no_color: Option<&'a str>,
    pub term: Option<&'a str>,
    pub tty: bool,
}

/// Whether colors are drawn. `auto` means color only on a terminal that is not `dumb` and without a non-empty `NO_COLOR`
/// (the convention at no-color.org); an explicit `always` or `never` is the user's word and wins over the environment.
pub fn resolve_color(mode: ColorMode, env: ColorEnv) -> bool {
    match mode {
        ColorMode::Always => true,
        ColorMode::Never => false,
        ColorMode::Auto => env.tty && env.term != Some("dumb") && env.no_color.is_none_or(str::is_empty),
    }
}

/// The modifier that stands in for a foreground color when colors are off, so nothing is told apart by color alone:
/// grey is dim (stopped, hints), red is bold (errors, destructive), yellow is italic (warnings, filters, paused) and
/// cyan is underlined (headers, buttons, keys). Green, blue and the rest carry a text or a shape already (`live`, the
/// state symbols, the sparklines).
pub fn fallback_modifier(color: Color) -> Modifier {
    match color {
        Color::DarkGray => Modifier::DIM,
        Color::Red | Color::LightRed => Modifier::BOLD,
        Color::Yellow | Color::LightYellow => Modifier::ITALIC,
        Color::Cyan | Color::LightCyan => Modifier::UNDERLINED,
        _ => Modifier::empty(),
    }
}

/// The style without any color: what the no-color mode draws. The foreground becomes its fallback modifier, and a
/// background color becomes reversed video, so a highlight (a search match) is still told apart.
pub fn without_color(style: Style) -> Style {
    let mut plain = Style::new();
    plain.add_modifier = style.add_modifier;
    plain.sub_modifier = style.sub_modifier;
    if let Some(fg) = style.fg {
        plain.add_modifier |= fallback_modifier(fg);
    }
    if matches!(style.bg, Some(bg) if bg != Color::Reset) {
        plain = plain.add_modifier(Modifier::REVERSED);
    }
    plain
}

/// The line as spans. With `color` off every escape sequence is removed and the text is plain.
pub fn parse_ansi(line: &str) -> Vec<Span> {
    group(&styled_chars(line, true))
}

/// Groups consecutive characters of the same style.
pub fn group(chars: &[StyledChar]) -> Vec<Span> {
    let mut spans: Vec<Span> = Vec::new();
    for c in chars {
        match spans.last_mut() {
            Some(last) if last.style == c.style => last.text.push(c.ch),
            _ => spans.push(Span { text: c.ch.to_string(), style: c.style }),
        }
    }
    spans
}

/// The visible characters of the line. With `color` off, SGR sequences are removed like any other.
pub fn styled_chars(line: &str, color: bool) -> Vec<StyledChar> {
    let mut out = Vec::with_capacity(line.len());
    let mut style = Style::new();
    let mut chars = line.char_indices().peekable();
    while let Some((raw, ch)) = chars.next() {
        match ch {
            '\x1b' => match chars.peek().map(|&(_, c)| c) {
                Some('[') => {
                    chars.next();
                    // Parameters 0x30-0x3F, intermediates 0x20-0x2F, one final byte 0x40-0x7E.
                    let mut params = String::new();
                    let mut final_byte = None;
                    while let Some(&(_, c)) = chars.peek() {
                        match c {
                            '\x30'..='\x3f' | '\x20'..='\x2f' => {
                                params.push(c);
                                chars.next();
                            }
                            '\x40'..='\x7e' => {
                                final_byte = Some(c);
                                chars.next();
                                break;
                            }
                            // Not a valid sequence: drop what we read and let this character be handled normally.
                            _ => break,
                        }
                    }
                    if final_byte == Some('m')
                        && color
                        && params.bytes().all(|b| b.is_ascii_digit() || b == b';' || b == b':')
                    {
                        style = apply_sgr(style, &params);
                    }
                }
                // OSC, DCS, SOS, PM, APC: a string ended by BEL or by ST (`ESC \`); a truncated one eats the rest.
                Some(']' | 'P' | 'X' | '^' | '_') => {
                    chars.next();
                    while let Some((_, c)) = chars.next() {
                        if c == '\x07' {
                            break;
                        }
                        if c == '\x1b' {
                            if matches!(chars.peek(), Some(&(_, '\\'))) {
                                chars.next();
                            }
                            break;
                        }
                    }
                }
                // Two-character sequences (`ESC c`, `ESC 7`...), with optional intermediates (`ESC ( B`).
                Some(_) => {
                    while let Some(&(_, c)) = chars.peek() {
                        chars.next();
                        if !('\x20'..='\x2f').contains(&c) {
                            break;
                        }
                    }
                }
                None => {}
            },
            '\t' => out.extend(std::iter::repeat_n(StyledChar { ch: ' ', style, raw }, 4)),
            c if c.is_control() => {}
            c => out.push(StyledChar { ch: c, style, raw }),
        }
    }
    out
}

const BASIC: [Color; 8] =
    [Color::Black, Color::Red, Color::Green, Color::Yellow, Color::Blue, Color::Magenta, Color::Cyan, Color::Gray];
const BRIGHT: [Color; 8] = [
    Color::DarkGray,
    Color::LightRed,
    Color::LightGreen,
    Color::LightYellow,
    Color::LightBlue,
    Color::LightMagenta,
    Color::LightCyan,
    Color::White,
];

/// Applies the parameters of one SGR sequence to `style`. Unknown codes are ignored.
fn apply_sgr(mut style: Style, params: &str) -> Style {
    let codes: Vec<Option<u32>> =
        params.split([';', ':']).map(|p| if p.is_empty() { Some(0) } else { p.parse().ok() }).collect();
    let mut i = 0;
    while i < codes.len() {
        let Some(code) = codes[i] else {
            i += 1;
            continue;
        };
        i += 1;
        match code {
            0 => style = Style::new(),
            1 => style = style.add_modifier(Modifier::BOLD),
            22 => style.add_modifier.remove(Modifier::BOLD),
            4 => style = style.add_modifier(Modifier::UNDERLINED),
            24 => style.add_modifier.remove(Modifier::UNDERLINED),
            30..=37 => style = style.fg(BASIC[(code - 30) as usize]),
            90..=97 => style = style.fg(BRIGHT[(code - 90) as usize]),
            40..=47 => style = style.bg(BASIC[(code - 40) as usize]),
            100..=107 => style = style.bg(BRIGHT[(code - 100) as usize]),
            39 => style.fg = None,
            49 => style.bg = None,
            38 | 48 => {
                let color = match codes.get(i).copied().flatten() {
                    Some(5) => {
                        let color = codes.get(i + 1).copied().flatten().and_then(|n| u8::try_from(n).ok());
                        i += 2;
                        color.map(Color::Indexed)
                    }
                    Some(2) => {
                        let rgb: Vec<u8> = (1..=3)
                            .filter_map(|k| codes.get(i + k).copied().flatten().and_then(|n| u8::try_from(n).ok()))
                            .collect();
                        i += 4;
                        (rgb.len() == 3).then(|| Color::Rgb(rgb[0], rgb[1], rgb[2]))
                    }
                    _ => None,
                };
                if let Some(color) = color {
                    style = if code == 38 { style.fg(color) } else { style.bg(color) };
                }
            }
            _ => {}
        }
    }
    style
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(spans: &[Span]) -> String {
        spans.iter().map(|s| s.text.as_str()).collect()
    }

    #[test]
    fn plain_text_is_one_unstyled_span() {
        assert_eq!(parse_ansi("hello"), [Span { text: "hello".into(), style: Style::new() }]);
        assert!(parse_ansi("").is_empty());
    }

    #[test]
    fn red_then_reset() {
        let spans = parse_ansi("\x1b[31mred\x1b[0m plain");
        assert_eq!(spans.len(), 2);
        assert_eq!((spans[0].text.as_str(), spans[0].style), ("red", Style::new().fg(Color::Red)));
        assert_eq!((spans[1].text.as_str(), spans[1].style), (" plain", Style::new()));
    }

    #[test]
    fn every_sgr_code() {
        let one = |code: &str| parse_ansi(&format!("\x1b[{code}mx"))[0].style;
        assert_eq!(one("1"), Style::new().add_modifier(Modifier::BOLD));
        assert_eq!(one("4"), Style::new().add_modifier(Modifier::UNDERLINED));
        assert_eq!(one("1;22"), Style::new());
        assert_eq!(one("4;24"), Style::new());
        assert_eq!(one("32"), Style::new().fg(Color::Green));
        assert_eq!(one("37"), Style::new().fg(Color::Gray));
        assert_eq!(one("90"), Style::new().fg(Color::DarkGray));
        assert_eq!(one("97"), Style::new().fg(Color::White));
        assert_eq!(one("44"), Style::new().bg(Color::Blue));
        assert_eq!(one("103"), Style::new().bg(Color::LightYellow));
        assert_eq!(one("38;5;208"), Style::new().fg(Color::Indexed(208)));
        assert_eq!(one("48;5;17"), Style::new().bg(Color::Indexed(17)));
        assert_eq!(one("38;2;10;20;30"), Style::new().fg(Color::Rgb(10, 20, 30)));
        assert_eq!(one("48;2;1;2;3"), Style::new().bg(Color::Rgb(1, 2, 3)));
        assert_eq!(one("31;1;4"), Style::new().fg(Color::Red).add_modifier(Modifier::BOLD | Modifier::UNDERLINED));
        assert_eq!(one("31;39"), Style::new());
        assert_eq!(one("41;49"), Style::new());
        assert_eq!(one("31;0"), Style::new());
        assert_eq!(one(""), Style::new());
        // Unknown or out-of-range codes change nothing and do not break the rest.
        assert_eq!(one("38;5;300;1"), Style::new().add_modifier(Modifier::BOLD));
        assert_eq!(one("99999999999999"), Style::new());
        assert_eq!(one("38;2;1;2"), Style::new());
    }

    #[test]
    fn truncated_sequences_are_dropped() {
        assert_eq!(text(&parse_ansi("ab\x1b")), "ab");
        assert_eq!(text(&parse_ansi("ab\x1b[")), "ab");
        assert_eq!(text(&parse_ansi("ab\x1b[31")), "ab");
        assert_eq!(text(&parse_ansi("ab\x1b]0;title")), "ab");
        assert_eq!(text(&parse_ansi("ab\x1b[3\x01cd")), "abcd");
        // A truncated color code does not leave a half-applied style.
        assert_eq!(parse_ansi("\x1b[38;5mx")[0].style, Style::new());
    }

    #[test]
    fn non_sgr_sequences_are_removed() {
        assert_eq!(text(&parse_ansi("a\x1b[2Jb")), "ab");
        assert_eq!(text(&parse_ansi("a\x1b[H\x1b[10;5Hb")), "ab");
        assert_eq!(text(&parse_ansi("a\x1b[?25lb\x1b[1Ac")), "abc");
        assert_eq!(text(&parse_ansi("a\x1b]0;evil title\x07b")), "ab");
        assert_eq!(text(&parse_ansi("a\x1b]0;evil title\x1b\\b")), "ab");
        assert_eq!(text(&parse_ansi("a\x1bPdata\x1b\\b")), "ab");
        assert_eq!(text(&parse_ansi("a\x1bcb\x1b7c\x1b(Bd")), "abcd");
        // Not SGR even if it ends in m with odd parameters.
        assert_eq!(text(&parse_ansi("a\x1b[?1mb")), "ab");
        assert_eq!(parse_ansi("\x1b[?1mx")[0].style, Style::new());
    }

    #[test]
    fn control_characters_are_removed() {
        assert_eq!(text(&parse_ansi("a\rb\x07c\x08d\x7fe\u{9b}f")), "abcdef");
        assert_eq!(text(&parse_ansi("a\tb")), "a    b");
    }

    #[test]
    fn utf8_is_kept() {
        let spans = parse_ansi("\x1b[32mcafè → 日本語 🚀\x1b[0m!");
        assert_eq!(text(&spans), "cafè → 日本語 🚀!");
        assert_eq!(spans[0].style, Style::new().fg(Color::Green));
    }

    #[test]
    fn raw_offsets_point_at_the_original_text() {
        let line = "\x1b[31mré\x1b[0mx";
        let chars = styled_chars(line, true);
        let raw: Vec<(char, usize)> = chars.iter().map(|c| (c.ch, c.raw)).collect();
        assert_eq!(raw, [('r', 5), ('é', 6), ('x', 12)]);
        assert_eq!(&line[5..8], "ré");
    }

    #[test]
    fn long_line_is_handled() {
        let line = format!("\x1b[31m{}\x1b[0m", "a".repeat(200_000));
        let spans = parse_ansi(&line);
        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].text.len(), 200_000);
        let many = "\x1b[".repeat(50_000);
        assert!(parse_ansi(&many).is_empty());
    }

    #[test]
    fn no_color_removes_sgr_too() {
        let plain: String = styled_chars("\x1b[1;31mbold red\x1b[0m", false).iter().map(|c| c.ch).collect();
        assert_eq!(plain, "bold red");
        assert!(styled_chars("\x1b[1;31mx", false).iter().all(|c| c.style == Style::new()));
    }

    #[test]
    fn no_color_variable() {
        let tty = ColorEnv { tty: true, ..ColorEnv::default() };
        assert!(resolve_color(ColorMode::Auto, tty));
        assert!(resolve_color(ColorMode::Auto, ColorEnv { no_color: Some(""), term: Some("xterm"), ..tty }));
        assert!(!resolve_color(ColorMode::Auto, ColorEnv { no_color: Some("1"), ..tty }));
        assert!(!resolve_color(ColorMode::Auto, ColorEnv { no_color: Some("0"), ..tty }));
        assert!(!resolve_color(ColorMode::Auto, ColorEnv { term: Some("dumb"), ..tty }));
        assert!(!resolve_color(ColorMode::Auto, ColorEnv::default()), "not a terminal");
        // An explicit choice wins over the environment.
        let hostile = ColorEnv { no_color: Some("1"), term: Some("dumb"), tty: false };
        assert!(resolve_color(ColorMode::Always, hostile));
        assert!(!resolve_color(ColorMode::Never, tty));
        assert_eq!(ColorMode::parse("never"), Some(ColorMode::Never));
        assert_eq!(ColorMode::parse("true"), None);
    }

    #[test]
    fn without_color_keeps_only_modifiers() {
        let style = Style::new().fg(Color::Red).bg(Color::Yellow).add_modifier(Modifier::BOLD);
        let plain = without_color(style);
        assert_eq!((plain.fg, plain.bg), (None, None));
        assert_eq!(plain, Style::new().add_modifier(Modifier::BOLD | Modifier::REVERSED));
        assert_eq!(without_color(Style::new().fg(Color::DarkGray)), Style::new().add_modifier(Modifier::DIM));
        assert_eq!(without_color(Style::new().fg(Color::Cyan)), Style::new().add_modifier(Modifier::UNDERLINED));
        assert_eq!(without_color(Style::new().fg(Color::Green)), Style::new());
        assert_eq!(without_color(Style::new().bg(Color::Reset)), Style::new());
    }
}
