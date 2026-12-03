//! Every color and border of the interface. The drawing code asks `theme::get()` and never writes a `Color::`
//! itself (a test checks it), so a theme changes the whole look from one place.

use std::sync::RwLock;

use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, BorderType};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    /// Background of the whole screen and the color of the text that has none of its own. Both `Reset` leave the
    /// terminal's own (the built-in dark and light themes); the colored palettes set both.
    pub background: Color,
    pub text: Color,
    /// Border of the boxes, and of the one that has the focus.
    pub border: Color,
    pub border_active: Color,
    pub border_type: BorderType,
    /// The selected row or menu entry. Both `Reset` means "swap the terminal colors" (reversed video).
    pub selected_fg: Color,
    pub selected_bg: Color,
    /// The current tab. Both `Reset` is reversed video, like the selected row.
    pub tab_fg: Color,
    pub tab_bg: Color,
    /// Header of the tables, and the keys in the help, the buttons and the field of the filter.
    pub header: Color,
    pub accent: Color,
    /// States of the containers.
    pub running: Color,
    pub healthy: Color,
    pub starting: Color,
    pub unhealthy: Color,
    pub exited: Color,
    pub exited_error: Color,
    pub paused: Color,
    pub restarting: Color,
    pub created: Color,
    pub dead: Color,
    /// Graphs.
    pub chart_cpu: Color,
    pub chart_memory: Color,
    /// General purpose: good news, warnings, errors, and what is of less importance.
    pub ok: Color,
    pub warn: Color,
    pub error: Color,
    pub dim: Color,
    /// The matches of the search in the logs.
    pub match_fg: Color,
    pub match_bg: Color,
    /// Border of the confirmations that cannot be undone, and of the other ones; of the alerts.
    pub confirm_danger: Color,
    pub confirm_warn: Color,
    pub alert: Color,
}

impl Default for Theme {
    /// The colors the interface has always had: for a dark terminal.
    fn default() -> Self {
        Self {
            background: Color::Reset,
            text: Color::Reset,
            border: Color::Reset,
            border_active: Color::Cyan,
            border_type: BorderType::Plain,
            selected_fg: Color::Reset,
            selected_bg: Color::Reset,
            tab_fg: Color::Reset,
            tab_bg: Color::Reset,
            header: Color::Cyan,
            accent: Color::Cyan,
            running: Color::Green,
            healthy: Color::Green,
            starting: Color::Yellow,
            unhealthy: Color::Red,
            exited: Color::DarkGray,
            exited_error: Color::Red,
            paused: Color::Yellow,
            restarting: Color::Yellow,
            created: Color::Gray,
            dead: Color::Red,
            chart_cpu: Color::Green,
            chart_memory: Color::Blue,
            ok: Color::Green,
            warn: Color::Yellow,
            error: Color::Red,
            dim: Color::DarkGray,
            match_fg: Color::Black,
            match_bg: Color::Yellow,
            confirm_danger: Color::Red,
            confirm_warn: Color::Yellow,
            alert: Color::Yellow,
        }
    }
}

fn pair(fg: Color, bg: Color, plain: Modifier) -> Style {
    if fg == Color::Reset && bg == Color::Reset { Style::new().add_modifier(plain) } else { Style::new().fg(fg).bg(bg) }
}

impl Theme {
    /// The style of the selected row or entry.
    pub fn selected(&self) -> Style {
        pair(self.selected_fg, self.selected_bg, Modifier::REVERSED)
    }

    /// The style of the current tab (always bold).
    pub fn tab(&self) -> Style {
        pair(self.tab_fg, self.tab_bg, Modifier::REVERSED).add_modifier(Modifier::BOLD)
    }

    /// The style of a foreground color alone.
    pub fn fg(color: Color) -> Style {
        Style::new().fg(color)
    }

    /// A box with the border of the theme.
    pub fn block(&self) -> Block<'static> {
        self.block_colored(self.border)
    }

    /// A box with the border of the theme in another color (the focused one, a confirmation).
    pub fn block_colored(&self, color: Color) -> Block<'static> {
        Block::bordered().border_type(self.border_type).border_style(Style::new().fg(color))
    }

    /// The box of the panel that has the focus: its own color **and** a heavier line, so it stands out in the `mono`
    /// theme and on a terminal without colors too.
    pub fn block_active(&self) -> Block<'static> {
        let heavier = if self.border_type == BorderType::Thick { BorderType::Double } else { BorderType::Thick };
        self.block_colored(self.border_active).border_type(heavier)
    }

    /// The style of a match of the search.
    pub fn matched(&self) -> Style {
        Style::new().fg(self.match_fg).bg(self.match_bg)
    }
}

impl Theme {
    /// Puts the background of the theme under every cell that has none of its own, and its text color on the text that
    /// has none (a selected row, reversed video of both, keeps looking selected).
    pub fn paint_screen(&self, cells: &mut [ratatui::buffer::Cell]) {
        if self.background == Color::Reset && self.text == Color::Reset {
            return;
        }
        for cell in cells {
            if cell.bg == Color::Reset {
                cell.bg = self.background;
            }
            if cell.fg == Color::Reset {
                cell.fg = self.text;
            }
        }
    }
}

/// Takes the colors off a cell of the screen (`--no-color`).
pub fn clear_colors(cell: &mut ratatui::buffer::Cell) {
    cell.fg = Color::Reset;
    cell.bg = Color::Reset;
}

static CURRENT: RwLock<Option<Theme>> = RwLock::new(None);

/// The theme in use: the default one until `set` is called.
pub fn get() -> Theme {
    CURRENT.read().ok().and_then(|theme| *theme).unwrap_or_default()
}

/// Makes `theme` the one in use.
pub fn set(theme: Theme) {
    if let Ok(mut current) = CURRENT.write() {
        *current = Some(theme);
    }
}

/// The colors a built-in theme is made of; everything else of a theme comes from the default one.
struct Palette {
    name: &'static str,
    /// Active border, header and keys; the current graph color of the memory.
    accent: (u8, u8, u8),
    green: (u8, u8, u8),
    yellow: (u8, u8, u8),
    red: (u8, u8, u8),
    /// What is of less importance (stopped, dim).
    gray: (u8, u8, u8),
    blue: (u8, u8, u8),
    /// The background of the screen and the color of the plain text.
    background: (u8, u8, u8),
    text: (u8, u8, u8),
}

/// A palette: the six colors (accent, green, yellow, red, gray, blue) and the two of the screen (background, text).
const fn p(name: &'static str, colors: [(u8, u8, u8); 6], screen: [(u8, u8, u8); 2]) -> Palette {
    let [accent, green, yellow, red, gray, blue] = colors;
    let [background, text] = screen;
    Palette { name, accent, green, yellow, red, gray, blue, background, text }
}

/// The colored themes, after well-known palettes (the names are proper names, never translated). They only set the
/// colors of the text and the background of the screen.
static PALETTES: &[Palette] = &[
    p(
        "solarized-dark",
        [(38, 139, 210), (133, 153, 0), (181, 137, 0), (220, 50, 47), (131, 148, 150), (42, 161, 152)],
        [(0, 43, 54), (131, 148, 150)],
    ),
    p(
        "solarized-light",
        [(38, 139, 210), (133, 153, 0), (181, 137, 0), (220, 50, 47), (101, 123, 131), (42, 161, 152)],
        [(253, 246, 227), (101, 123, 131)],
    ),
    p(
        "dracula",
        [(189, 147, 249), (80, 250, 123), (241, 250, 140), (255, 85, 85), (98, 114, 164), (139, 233, 253)],
        [(40, 42, 54), (248, 248, 242)],
    ),
    p(
        "nord",
        [(136, 192, 208), (163, 190, 140), (235, 203, 139), (191, 97, 106), (129, 161, 193), (94, 129, 172)],
        [(46, 52, 64), (216, 222, 233)],
    ),
    p(
        "gruvbox-dark",
        [(131, 165, 152), (184, 187, 38), (250, 189, 47), (251, 73, 52), (168, 153, 132), (69, 133, 136)],
        [(40, 40, 40), (235, 219, 178)],
    ),
    p(
        "gruvbox-light",
        [(7, 102, 120), (121, 116, 14), (181, 118, 20), (157, 0, 6), (102, 92, 84), (69, 133, 136)],
        [(251, 241, 199), (60, 56, 54)],
    ),
    p(
        "monokai",
        [(102, 217, 239), (166, 226, 46), (230, 219, 116), (249, 38, 114), (117, 113, 94), (174, 129, 255)],
        [(39, 40, 34), (248, 248, 242)],
    ),
    p(
        "one-dark",
        [(97, 175, 239), (152, 195, 121), (229, 192, 123), (224, 108, 117), (92, 99, 112), (198, 120, 221)],
        [(40, 44, 52), (171, 178, 191)],
    ),
    p(
        "tokyo-night",
        [(122, 162, 247), (158, 206, 106), (224, 175, 104), (247, 118, 142), (86, 95, 137), (187, 154, 247)],
        [(26, 27, 38), (192, 202, 245)],
    ),
    p(
        "catppuccin-mocha",
        [(137, 180, 250), (166, 227, 161), (249, 226, 175), (243, 139, 168), (127, 132, 156), (203, 166, 247)],
        [(30, 30, 46), (205, 214, 244)],
    ),
    p(
        "catppuccin-latte",
        [(30, 102, 245), (64, 160, 43), (223, 142, 29), (210, 15, 57), (108, 111, 133), (136, 57, 239)],
        [(239, 241, 245), (76, 79, 105)],
    ),
    p(
        "github-dark",
        [(88, 166, 255), (63, 185, 80), (210, 153, 34), (248, 81, 73), (139, 148, 158), (188, 140, 255)],
        [(13, 17, 23), (201, 209, 217)],
    ),
    p(
        "github-light",
        [(9, 105, 218), (26, 127, 55), (154, 103, 0), (207, 34, 46), (87, 96, 106), (130, 80, 223)],
        [(255, 255, 255), (36, 41, 47)],
    ),
    p(
        "ayu-dark",
        [(57, 186, 230), (170, 217, 76), (255, 180, 84), (240, 113, 120), (108, 115, 128), (210, 166, 255)],
        [(11, 14, 20), (179, 177, 173)],
    ),
    p(
        "everforest",
        [(127, 187, 179), (167, 192, 128), (219, 188, 127), (230, 126, 128), (133, 146, 137), (214, 153, 182)],
        [(45, 53, 59), (211, 198, 170)],
    ),
    p(
        "rose-pine",
        [(196, 167, 231), (156, 207, 216), (246, 193, 119), (235, 111, 146), (110, 106, 134), (49, 116, 143)],
        [(25, 23, 36), (224, 222, 244)],
    ),
    p(
        "high-contrast",
        [(0, 255, 255), (0, 255, 0), (255, 255, 0), (255, 64, 64), (192, 192, 192), (92, 160, 255)],
        [(0, 0, 0), (255, 255, 255)],
    ),
];

/// The built-in themes, chosen by `[theme] name`, `--theme` or the theme menu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Preset {
    /// For a dark terminal: the colors the interface has always had.
    #[default]
    Dark,
    /// For a light terminal: no yellow or pale colors that vanish on white.
    Light,
    /// No colors at all: the terminal's own, with bold and reversed video.
    Mono,
    /// One of `PALETTES`, by position.
    Palette(usize),
}

impl Preset {
    /// Every theme, in the order of the menu.
    pub fn all() -> Vec<Self> {
        [Self::Dark, Self::Light]
            .into_iter()
            .chain((0..PALETTES.len()).map(Self::Palette))
            .chain([Self::Mono])
            .collect()
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::all().into_iter().find(|p| p.name().eq_ignore_ascii_case(text.trim()))
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::Mono => "mono",
            Self::Palette(i) => PALETTES[i].name,
        }
    }

    pub fn theme(self) -> Theme {
        match self {
            Self::Dark => Theme::default(),
            Self::Light => Theme::light(),
            Self::Mono => Theme::mono(),
            Self::Palette(i) => Theme::from_palette(&PALETTES[i]),
        }
    }
}

/// Names of the colors a `[theme]` can set (`border_type` and `name` are the other two entries of the table).
pub const KEYS: &[&str] = &[
    "background",
    "text",
    "border",
    "border_active",
    "selected_fg",
    "selected_bg",
    "tab_fg",
    "tab_bg",
    "header",
    "accent",
    "running",
    "healthy",
    "starting",
    "unhealthy",
    "exited",
    "exited_error",
    "paused",
    "restarting",
    "created",
    "dead",
    "chart_cpu",
    "chart_memory",
    "ok",
    "warn",
    "error",
    "dim",
    "match_fg",
    "match_bg",
    "confirm_danger",
    "confirm_warn",
    "alert",
];

/// The entry of the theme with this name, for reading or changing it.
fn slot<'a>(theme: &'a mut Theme, key: &str) -> Option<&'a mut Color> {
    Some(match key {
        "background" => &mut theme.background,
        "text" => &mut theme.text,
        "border" => &mut theme.border,
        "border_active" => &mut theme.border_active,
        "selected_fg" => &mut theme.selected_fg,
        "selected_bg" => &mut theme.selected_bg,
        "tab_fg" => &mut theme.tab_fg,
        "tab_bg" => &mut theme.tab_bg,
        "header" => &mut theme.header,
        "accent" => &mut theme.accent,
        "running" => &mut theme.running,
        "healthy" => &mut theme.healthy,
        "starting" => &mut theme.starting,
        "unhealthy" => &mut theme.unhealthy,
        "exited" => &mut theme.exited,
        "exited_error" => &mut theme.exited_error,
        "paused" => &mut theme.paused,
        "restarting" => &mut theme.restarting,
        "created" => &mut theme.created,
        "dead" => &mut theme.dead,
        "chart_cpu" => &mut theme.chart_cpu,
        "chart_memory" => &mut theme.chart_memory,
        "ok" => &mut theme.ok,
        "warn" => &mut theme.warn,
        "error" => &mut theme.error,
        "dim" => &mut theme.dim,
        "match_fg" => &mut theme.match_fg,
        "match_bg" => &mut theme.match_bg,
        "confirm_danger" => &mut theme.confirm_danger,
        "confirm_warn" => &mut theme.confirm_warn,
        "alert" => &mut theme.alert,
        _ => return None,
    })
}

/// A color as written: an ANSI name (any capitals; `-`, `_` and spaces are ignored), `#RRGGBB`, or `reset` for the
/// color of the terminal itself. `None` when it is none of those.
pub fn parse_color(text: &str) -> Option<Color> {
    let text = text.trim();
    if let Some(hex) = text.strip_prefix('#') {
        let valid = hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit());
        let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
        return valid.then(|| Some(Color::Rgb(byte(0)?, byte(2)?, byte(4)?))).flatten();
    }
    let name: String = text.chars().filter(|c| !matches!(c, '-' | '_' | ' ')).collect::<String>().to_lowercase();
    Some(match name.as_str() {
        "reset" | "transparent" | "default" => Color::Reset,
        "black" => Color::Black,
        "red" => Color::Red,
        "green" => Color::Green,
        "yellow" => Color::Yellow,
        "blue" => Color::Blue,
        "magenta" => Color::Magenta,
        "cyan" => Color::Cyan,
        "gray" | "grey" => Color::Gray,
        "darkgray" | "darkgrey" | "brightblack" => Color::DarkGray,
        "lightred" | "brightred" => Color::LightRed,
        "lightgreen" | "brightgreen" => Color::LightGreen,
        "lightyellow" | "brightyellow" => Color::LightYellow,
        "lightblue" | "brightblue" => Color::LightBlue,
        "lightmagenta" | "brightmagenta" => Color::LightMagenta,
        "lightcyan" | "brightcyan" => Color::LightCyan,
        "white" | "brightwhite" => Color::White,
        _ => return None,
    })
}

/// The text that `parse_color` reads back as the same color.
pub fn color_text(color: Color) -> String {
    match color {
        Color::Reset => "reset".to_owned(),
        Color::Black => "black".to_owned(),
        Color::Red => "red".to_owned(),
        Color::Green => "green".to_owned(),
        Color::Yellow => "yellow".to_owned(),
        Color::Blue => "blue".to_owned(),
        Color::Magenta => "magenta".to_owned(),
        Color::Cyan => "cyan".to_owned(),
        Color::Gray => "gray".to_owned(),
        Color::DarkGray => "dark-gray".to_owned(),
        Color::LightRed => "light-red".to_owned(),
        Color::LightGreen => "light-green".to_owned(),
        Color::LightYellow => "light-yellow".to_owned(),
        Color::LightBlue => "light-blue".to_owned(),
        Color::LightMagenta => "light-magenta".to_owned(),
        Color::LightCyan => "light-cyan".to_owned(),
        Color::White => "white".to_owned(),
        Color::Rgb(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}"),
        // Not writable in a theme file: show the equivalent color.
        Color::Indexed(n) => {
            let (r, g, b) = rgb_of(Color::Indexed(n)).unwrap_or((0, 0, 0));
            format!("#{r:02x}{g:02x}{b:02x}")
        }
    }
}

pub fn parse_border(text: &str) -> Option<BorderType> {
    BORDERS.iter().find(|(name, _)| name.eq_ignore_ascii_case(text.trim())).map(|(_, border)| *border)
}

pub fn border_name(border: BorderType) -> &'static str {
    BORDERS.iter().find(|(_, b)| *b == border).map_or("plain", |(name, _)| name)
}

const BORDERS: [(&str, BorderType); 4] = [
    ("rounded", BorderType::Rounded),
    ("plain", BorderType::Plain),
    ("double", BorderType::Double),
    ("thick", BorderType::Thick),
];

impl Theme {
    /// The colors for a light terminal: dark enough to read on white (each has a contrast of at least 3 with it).
    pub fn light() -> Self {
        let (blue, green, amber, red, gray) = (
            Color::Rgb(0, 95, 175),
            Color::Rgb(0, 135, 0),
            Color::Rgb(175, 95, 0),
            Color::Rgb(215, 0, 0),
            Color::Rgb(128, 128, 128),
        );
        Self {
            border_active: blue,
            header: blue,
            accent: blue,
            running: green,
            healthy: green,
            starting: amber,
            unhealthy: red,
            exited: gray,
            exited_error: red,
            paused: amber,
            restarting: amber,
            created: gray,
            dead: red,
            chart_cpu: green,
            chart_memory: blue,
            ok: green,
            warn: amber,
            error: red,
            dim: gray,
            confirm_danger: red,
            confirm_warn: amber,
            alert: amber,
            ..Self::default()
        }
    }

    /// Only the terminal's own colors: states are told apart by the symbols and the text, not by color.
    pub fn mono() -> Self {
        let plain = Color::Reset;
        Self {
            border_active: plain,
            header: plain,
            accent: plain,
            running: plain,
            healthy: plain,
            starting: plain,
            unhealthy: plain,
            exited: Color::DarkGray,
            exited_error: plain,
            paused: plain,
            restarting: plain,
            created: Color::DarkGray,
            dead: plain,
            chart_cpu: plain,
            chart_memory: plain,
            ok: plain,
            warn: plain,
            error: plain,
            dim: Color::DarkGray,
            match_fg: Color::Reset,
            match_bg: Color::Reset,
            confirm_danger: plain,
            confirm_warn: plain,
            alert: plain,
            ..Self::default()
        }
    }

    fn from_palette(palette: &Palette) -> Self {
        let c = |(r, g, b): (u8, u8, u8)| Color::Rgb(r, g, b);
        let (accent, green, yellow, red, gray, blue) =
            (c(palette.accent), c(palette.green), c(palette.yellow), c(palette.red), c(palette.gray), c(palette.blue));
        Self {
            background: c(palette.background),
            text: c(palette.text),
            border_active: accent,
            header: accent,
            accent,
            running: green,
            healthy: green,
            starting: yellow,
            unhealthy: red,
            exited: gray,
            exited_error: red,
            paused: yellow,
            restarting: yellow,
            created: gray,
            dead: red,
            chart_cpu: green,
            chart_memory: blue,
            ok: green,
            warn: yellow,
            error: red,
            dim: gray,
            match_fg: Color::Black,
            match_bg: yellow,
            confirm_danger: red,
            confirm_warn: yellow,
            alert: yellow,
            ..Self::default()
        }
    }

    /// Sets the color called `key`; `false` when there is no such color.
    pub fn set_color(&mut self, key: &str, color: Color) -> bool {
        slot(self, key).map(|entry| *entry = color).is_some()
    }

    /// The color called `key`.
    pub fn color(&self, key: &str) -> Option<Color> {
        slot(&mut self.clone(), key).map(|entry| *entry)
    }

    /// The symbols of the scrollbar that sits on a border: the track is the same line as the border, and the thumb a
    /// heavier one, so it is told apart without colors.
    pub fn scroll_symbols(&self) -> (&'static str, &'static str) {
        match self.border_type {
            BorderType::Double => ("║", "█"),
            BorderType::Thick => ("┃", "█"),
            _ => ("│", "║"),
        }
    }
}

/// What a theme asks of the file: a preset, the colors set over it and the border, as written.
#[derive(Clone, Debug, Default)]
pub struct Settings {
    pub preset: Preset,
    pub border_type: Option<BorderType>,
    /// `(name of the color, color)` in the order they were set; a later one replaces an earlier one.
    pub colors: Vec<(String, Color)>,
}

/// Two settings are equal when they draw the same: a color written out equal to the preset's is no change.
impl PartialEq for Settings {
    fn eq(&self, other: &Self) -> bool {
        self.theme() == other.theme()
    }
}

impl Eq for Settings {}

impl Settings {
    /// The preset with the colors and the border over it.
    pub fn theme(&self) -> Theme {
        let mut theme = self.preset.theme();
        for (key, color) in &self.colors {
            theme.set_color(key, *color);
        }
        if let Some(border) = self.border_type {
            theme.border_type = border;
        }
        theme
    }

    /// Sets the entry `key` (`name`, `border_type` or a color) from text. A value that is not valid changes nothing
    /// and is the error: the caller reports it and the default stays.
    pub fn set(&mut self, key: &str, value: &str) -> Result<(), ()> {
        match key {
            "name" => self.preset = Preset::parse(value).ok_or(())?,
            "border_type" => self.border_type = Some(parse_border(value).ok_or(())?),
            _ if KEYS.contains(&key) => {
                let color = parse_color(value).ok_or(())?;
                self.colors.retain(|(k, _)| k != key);
                self.colors.push((key.to_owned(), color));
            }
            _ => return Err(()),
        }
        Ok(())
    }
}

/// Whether `key` (the part after `theme.`) is an entry of the table.
pub fn is_key(key: &str) -> bool {
    matches!(key, "name" | "border_type") || KEYS.contains(&key)
}

/// Approximate RGB of a color of the standard xterm palette, to judge legibility. `Reset` has none.
pub fn rgb_of(color: Color) -> Option<(u8, u8, u8)> {
    const BASIC: [(u8, u8, u8); 16] = [
        (0, 0, 0),
        (205, 0, 0),
        (0, 205, 0),
        (205, 205, 0),
        (0, 0, 238),
        (205, 0, 205),
        (0, 205, 205),
        (229, 229, 229),
        (127, 127, 127),
        (255, 0, 0),
        (0, 255, 0),
        (255, 255, 0),
        (92, 92, 255),
        (255, 0, 255),
        (0, 255, 255),
        (255, 255, 255),
    ];
    let basic = |n: usize| Some(BASIC[n]);
    match color {
        Color::Reset => None,
        Color::Black => basic(0),
        Color::Red => basic(1),
        Color::Green => basic(2),
        Color::Yellow => basic(3),
        Color::Blue => basic(4),
        Color::Magenta => basic(5),
        Color::Cyan => basic(6),
        Color::Gray => basic(7),
        Color::DarkGray => basic(8),
        Color::LightRed => basic(9),
        Color::LightGreen => basic(10),
        Color::LightYellow => basic(11),
        Color::LightBlue => basic(12),
        Color::LightMagenta => basic(13),
        Color::LightCyan => basic(14),
        Color::White => basic(15),
        Color::Rgb(r, g, b) => Some((r, g, b)),
        Color::Indexed(n @ 0..=15) => basic(usize::from(n)),
        Color::Indexed(n @ 16..=231) => {
            let level = |v: u8| if v == 0 { 0 } else { 55 + 40 * v };
            let n = n - 16;
            Some((level(n / 36), level(n / 6 % 6), level(n % 6)))
        }
        Color::Indexed(n) => {
            let gray = 8 + 10 * (n - 232);
            Some((gray, gray, gray))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WCAG contrast ratio of two colors (1 for the same, 21 for black on white); `None` if one is `Reset`.
    fn contrast(a: Color, b: Color) -> Option<f64> {
        let luminance = |(r, g, b): (u8, u8, u8)| {
            let lin = |v: u8| {
                let v = f64::from(v) / 255.0;
                if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
        };
        let (la, lb) = (luminance(rgb_of(a)?), luminance(rgb_of(b)?));
        Some((la.max(lb) + 0.05) / (la.min(lb) + 0.05))
    }

    /// Every color of the interface comes from `Theme`: no other file of the program names a `Color::` (the
    /// tests, and the ANSI codes of the logs, which are the colors of the program that wrote them, excepted).
    #[test]
    fn no_color_is_written_outside_the_theme() {
        let mut files = vec![std::path::PathBuf::from("src")];
        let mut offenders = Vec::new();
        while let Some(path) = files.pop() {
            if path.is_dir() {
                files.extend(std::fs::read_dir(&path).unwrap().map(|e| e.unwrap().path()));
                continue;
            }
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let skipped = ["theme.rs", "ansi.rs", "tests.rs"].contains(&name.as_str());
            if skipped || path.extension().is_none_or(|e| e != "rs") {
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            // The unit tests of a file come last, after `#[cfg(test)]`.
            let code = source.split("#[cfg(test)]").next().unwrap_or_default();
            if code.contains("Color::") {
                offenders.push(path.display().to_string());
            }
        }
        assert!(offenders.is_empty(), "Color:: outside theme.rs: {offenders:?}");
    }

    #[test]
    fn colors_are_read_by_name_hex_and_reset() {
        assert_eq!(parse_color("Red"), Some(Color::Red));
        assert_eq!(parse_color("  LIGHT-blue "), Some(Color::LightBlue));
        assert_eq!(parse_color("dark_gray"), Some(Color::DarkGray));
        assert_eq!(parse_color("DarkGrey"), Some(Color::DarkGray));
        assert_eq!(parse_color("reset"), Some(Color::Reset));
        assert_eq!(parse_color("#1A2b3C"), Some(Color::Rgb(0x1a, 0x2b, 0x3c)));
        for bad in ["", "#12345", "#1234567", "#12345g", "1a2b3c", "purple", "#é23456", "rgb(1,2,3)"] {
            assert_eq!(parse_color(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn a_color_written_out_is_read_back() {
        for color in [Color::Reset, Color::Red, Color::DarkGray, Color::LightCyan, Color::White, Color::Rgb(1, 2, 255)]
        {
            assert_eq!(parse_color(&color_text(color)), Some(color));
        }
        assert_eq!(parse_color(&color_text(Color::Indexed(25))), Some(Color::Rgb(0, 95, 175)));
        assert_eq!(parse_color(&color_text(Color::Indexed(16))), Some(Color::Rgb(0, 0, 0)));
    }

    #[test]
    fn borders_are_read_by_name() {
        for (name, border) in BORDERS {
            assert_eq!(parse_border(&name.to_uppercase()), Some(border));
            assert_eq!(border_name(border), name);
        }
        assert_eq!(parse_border("dotted"), None);
    }

    #[test]
    fn every_key_is_a_color_of_the_theme() {
        let mut theme = Theme::default();
        for key in KEYS {
            assert!(theme.set_color(key, Color::Magenta), "{key}");
            assert_eq!(theme.color(key), Some(Color::Magenta), "{key}");
        }
        assert!(!theme.set_color("nothing", Color::Red));
        // Each one is set by its own key: changing one leaves the rest as they were.
        let mut other = Theme::default();
        other.set_color("warn", Color::Magenta);
        assert_eq!(Theme { warn: Theme::default().warn, ..other }, Theme::default());
    }

    #[test]
    fn settings_apply_over_the_preset_in_order() {
        let mut settings = Settings::default();
        assert_eq!(settings.theme(), Theme::default());
        settings.set("name", "LIGHT").unwrap();
        assert_eq!(settings.theme(), Theme::light());
        settings.set("accent", "#ff0000").unwrap();
        settings.set("accent", "green").unwrap();
        settings.set("border_type", "rounded").unwrap();
        let theme = settings.theme();
        assert_eq!(
            (theme.accent, theme.border_type, theme.warn),
            (Color::Green, BorderType::Rounded, Theme::light().warn)
        );
        // A bad value changes nothing.
        assert!(settings.set("accent", "mauve").is_err());
        assert!(settings.set("name", "sepia").is_err());
        assert!(settings.set("border_type", "wavy").is_err());
        assert!(settings.set("nothing", "red").is_err());
        assert_eq!(settings.theme(), theme);
    }

    #[test]
    fn selection_and_tabs_swap_the_terminal_colors_unless_colors_are_set() {
        let theme = Theme::default();
        assert_eq!(theme.selected(), Style::new().add_modifier(Modifier::REVERSED));
        assert_eq!(theme.tab(), Style::new().add_modifier(Modifier::REVERSED | Modifier::BOLD));
        let custom = Theme { selected_fg: Color::Black, selected_bg: Color::Cyan, ..theme };
        assert_eq!(custom.selected(), Style::new().fg(Color::Black).bg(Color::Cyan));
    }

    /// The text colors of a built-in theme can be read on the background it is made for, and no pair of text and
    /// background is the same color.
    #[test]
    fn built_in_themes_are_legible() {
        for (preset, background) in [(Preset::Dark, Color::Black), (Preset::Light, Color::White)] {
            let theme = preset.theme();
            // (`match_fg` is black on yellow, so it may be the background of a dark terminal.)
            for key in KEYS.iter().filter(|key| !matches!(**key, "match_fg" | "background" | "text")) {
                assert_ne!(theme.color(key).unwrap(), background, "{} {key}", preset.name());
            }
            let pairs = [
                (theme.selected_fg, theme.selected_bg),
                (theme.tab_fg, theme.tab_bg),
                (theme.match_fg, theme.match_bg),
            ];
            // Both `Reset` is reversed video, which is always legible.
            for (fg, bg) in pairs.into_iter().filter(|pair| *pair != (Color::Reset, Color::Reset)) {
                assert_ne!(fg, bg, "{}", preset.name());
            }
            // Text (not the borders or the graphs) must stand out from the background.
            let text = [
                "header",
                "accent",
                "running",
                "healthy",
                "starting",
                "unhealthy",
                "exited",
                "exited_error",
                "paused",
                "restarting",
                "created",
                "dead",
                "ok",
                "warn",
                "error",
                "dim",
                "confirm_danger",
                "confirm_warn",
                "alert",
            ];
            for key in text {
                let ratio = contrast(theme.color(key).unwrap(), background).unwrap();
                assert!(ratio >= 3.0, "{} {key} has contrast {ratio:.1}", preset.name());
            }
            // The matches of the search read on their own background.
            assert!(contrast(theme.match_fg, theme.match_bg).unwrap() >= 3.0, "{}", preset.name());
        }
    }

    #[test]
    fn the_two_themes_differ_and_the_default_is_dark() {
        assert_eq!(Theme::default(), Preset::Dark.theme());
        assert_ne!(Preset::Dark.theme(), Preset::Light.theme());
        assert_eq!(Preset::parse("Dark"), Some(Preset::Dark));
        assert_eq!(Preset::parse("sepia"), None);
    }

    #[test]
    fn the_box_has_the_border_and_the_color_of_the_theme() {
        use ratatui::buffer::Buffer;
        use ratatui::layout::Rect;
        use ratatui::widgets::Widget;
        for (border, corner, side) in [
            (BorderType::Plain, "┌", "│"),
            (BorderType::Rounded, "╭", "│"),
            (BorderType::Double, "╔", "║"),
            (BorderType::Thick, "┏", "┃"),
        ] {
            let theme = Theme { border_type: border, border_active: Color::Magenta, ..Theme::default() };
            let area = Rect::new(0, 0, 4, 3);
            let mut buffer = Buffer::empty(area);
            theme.block_colored(theme.border_active).render(area, &mut buffer);
            assert_eq!(buffer[(0, 0)].symbol(), corner);
            assert_eq!(buffer[(0, 1)].symbol(), side);
            assert_eq!(theme.scroll_symbols().0, side, "the track of a scrollbar is the side of the box");
            assert_ne!(theme.scroll_symbols().1, side, "the thumb is told apart from the track");
            assert_eq!(buffer[(0, 0)].fg, Color::Magenta);
        }
    }

    /// `--no-color` and `[ui] color = "never"` still remove every color a theme sets (see `ui::draw`).
    #[test]
    fn a_theme_does_not_bring_back_the_colors_that_no_color_removed() {
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;
        use ratatui::widgets::Paragraph;
        let theme = Theme { header: Color::Rgb(1, 2, 3), selected_bg: Color::Red, ..Theme::light() };
        let mut terminal = Terminal::new(TestBackend::new(10, 3)).unwrap();
        terminal
            .draw(|frame| {
                frame.render_widget(
                    Paragraph::new("x").style(Theme::fg(theme.header)).block(theme.block()),
                    frame.area(),
                );
                for cell in &mut frame.buffer_mut().content {
                    clear_colors(cell);
                }
            })
            .unwrap();
        assert!(terminal.backend().buffer().content.iter().all(|c| c.fg == Color::Reset && c.bg == Color::Reset));
    }
}

#[cfg(test)]
mod preset_tests {
    use super::*;

    #[test]
    fn there_are_twenty_themes_with_unique_names_that_parse_back() {
        let all = Preset::all();
        assert_eq!(all.len(), 20);
        let names: std::collections::HashSet<&str> = all.iter().map(|p| p.name()).collect();
        assert_eq!(names.len(), 20);
        for preset in all {
            assert_eq!(Preset::parse(preset.name()), Some(preset));
        }
        assert_ne!(Preset::parse("nord").unwrap().theme(), Preset::Dark.theme());
    }

    #[test]
    fn a_palette_theme_paints_the_background_and_the_text_under_what_has_none() {
        let theme = Preset::parse("nord").unwrap().theme();
        assert_ne!(theme.background, Color::Reset);
        let mut cells = vec![ratatui::buffer::Cell::default(), {
            let mut cell = ratatui::buffer::Cell::default();
            cell.set_fg(Color::Red).set_bg(Color::Blue);
            cell
        }];
        theme.paint_screen(&mut cells);
        assert_eq!((cells[0].fg, cells[0].bg), (theme.text, theme.background));
        assert_eq!((cells[1].fg, cells[1].bg), (Color::Red, Color::Blue));
        // The terminal's own colors stay untouched in the built-in themes.
        let mut plain = vec![ratatui::buffer::Cell::default()];
        Preset::Dark.theme().paint_screen(&mut plain);
        assert_eq!((plain[0].fg, plain[0].bg), (Color::Reset, Color::Reset));
    }
}
