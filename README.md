# bitacle-node

**A terminal interface for Docker.** Browse and manage images, Compose services, containers, volumes and networks;
follow the relations between them (an image → the containers that use it → their volumes and networks); read logs,
statistics and processes; and do it all with the keyboard **or** the mouse, locally or on a remote server.

![bitacle-node demo](demo.gif)

- Single executable, no runtime dependencies (the translations are embedded).
- Linux. Talks to the Docker Engine API directly; the `docker` CLI is only needed for a few actions (see
  [Requirements](#requirements)).
- 15 languages, 20 color themes, every key remappable.
- Dual-licensed MIT / Apache-2.0.

> **Status: 0.1.0, first public version.** It is used daily, but expect rough edges. English and Catalan texts are
> written by hand; the other languages are machine translations: corrections are welcome.

## Contents

- [Features](#features)
- [Requirements](#requirements)
- [Installation](#installation)
- [Quick start](#quick-start)
- [The screen](#the-screen)
- [Keys](#keys)
- [Mouse](#mouse)
- [Menus](#menus)
- [Remote servers](#remote-servers)
- [Configuration](#configuration)
- [Languages](#languages)
- [Safety](#safety)
- [Troubleshooting](#troubleshooting)
- [Development](#development)
- [License](#license)

## Features

**Five tables, linked to each other**

- **Images**, **Services** (Compose), **Containers**, **Volumes** and **Networks**, each with a detail panel below.
- From any element, jump to the related ones: the containers of an image, the volumes of a container, the containers
  of a network... The path you followed is shown in the title (`Images > nginx:1 > Containers`) and you can go back
  step by step.
- Filter (by any field or by name, image, status...), sort by any column, hide stopped containers, choose and resize
  the columns, give any element your own label.

**Detail panel**

| Element | Views |
|---|---|
| Container | Inspect · Logs · Stats (CPU, memory, network and disk graphs) · Processes |
| Compose service | Containers · Config (labels) · Logs · Processes · Project logs |
| Image | Inspect · History (layers) |
| Volume | Inspect · Usage (size and references) |
| Network | Inspect · Containers |

- **Logs**: live follow, search with highlighted matches, case-sensitive switch, timestamps in your time zone,
  stdout/stderr filter, save to a file.
- **Stats**: CPU, memory and network columns in the containers table; graphs in the panel.

**Actions**

- Containers: start, stop, restart, pause, resume, remove, **shell** (`docker exec`), **attach**, open a published
  port in the browser, copy the ID / name / image to the clipboard.
- **Group actions**: stop, restart, pause, resume or remove the stopped containers of a Compose project, a Compose
  service or everything the table shows.
- **Compose**: up (project or service), rebuild and up, restart, recreate, down, and edit the Compose file.
- **Clean-up**: stopped containers, unused images, volumes and networks, build cache, `system prune`, always saying
  what will be removed and how much space is freed.
- **Custom commands** for any kind of element, with `{{id}}`, `{{name}}`, `{{image}}`, `{{project}}` and `{{service}}`
  placeholders.

**Everywhere**

- **Remote daemons** over `ssh://`, `tcp://`, `http://` and `unix://`, with named servers in `hosts.toml`
  and a menu to switch server without restarting.
- A **general menu** (`m`) that lists what can be done right now, so you do not need to learn the keys.
- Full **mouse** support: tabs, rows, menus, scrollbars, column headers, the panel border.
- Configuration file, command-line options for every setting, and the changes you make inside the program
  remembered between runs.

## Requirements

- **Linux** (x86_64; other architectures build from source).
- Access to a **Docker Engine**: the local socket (`/var/run/docker.sock`, so your user must be in the `docker`
  group) or a remote one.
- A terminal with 256 colors or true color, at least 80×24. Any modern one works (GNOME Terminal, Konsole, kitty,
  Alacritty, WezTerm, Windows Terminal with WSL, the VS Code terminal...).
- Optional, only for some actions:
  - the `docker` CLI for **shell**, **attach** and custom commands that call it;
  - `docker compose` (plugin) or `docker-compose` for the **Compose** actions;
  - the `ssh` client for `ssh://` servers;
  - `$VISUAL` or `$EDITOR` set, to edit the configuration and the Compose files from the program.

## Installation

### Prebuilt binary

Download `bitacle-node-<version>-x86_64-linux.tar.gz` from the
[Releases page](https://github.com/orix22/bitacle-node/releases), then:

```sh
tar xzf bitacle-node-0.1.0-x86_64-linux.tar.gz
sudo install bitacle-node-0.1.0-x86_64-linux/bitacle-node /usr/local/bin/
bitacle-node --version
```

The binary is statically linked (musl): it runs on any x86_64 Linux distribution. Each release also has a
`SHA256SUMS` file: `sha256sum -c SHA256SUMS`.

### From source

Needs a Rust toolchain with edition 2024 support (Rust 1.98 or newer, e.g. from [rustup](https://rustup.rs)).

```sh
cargo install --git https://github.com/orix22/bitacle-node --tag v0.1.0
```

or

```sh
git clone https://github.com/orix22/bitacle-node
cd bitacle-node
cargo build --release
./target/release/bitacle-node
```

`cargo build --release --no-default-features` embeds only English and Catalan (a smaller binary).

## Quick start

```sh
bitacle-node                      # the local daemon (DOCKER_HOST is honoured)
bitacle-node --host prod          # a named server of hosts.toml
bitacle-node --host ssh://deploy@prod.example:2222
bitacle-node --lang ca            # force a language
bitacle-node --print-config       # every option with its effective value, then exit
bitacle-node --help               # every command-line option
```

Inside the program: **`h`** shows the help, **`m`** the menu of what can be done now, **`q`** quits.

## The screen

```
 [1] Images | [2] Services | [3] Containers | [4] Volumes | [5] Networks        ← tabs
┌ prod > Containers ─────────────────────────────────────── 3 running (prod) ┐
│   ID           NAME        IMAGE          STATUS   PORTS        CPU   MEM  │  ← table
│ > 3f2a9c1b0d4e web         nginx:1        >        8080->80     0.3%  12MB │
│   9b8e7d6c5a4f db          postgres:16    >                     1.2%  48MB │
└ /web [name] ───────────────────────────────────────────────────────────────┘  ← filter
┌ [6] Inspect | [7] Logs | [8] Stats | [9] Processes ──────────── following ┐
│ 2026-12-03 15:55:08 GET /index.html 200                                    │  ← detail panel
└────────────────────────────────────────────────────────────────────────────┘
 h/? help | m menu | q quit | x actions | Enter follow | / filter | ,/. subview  ← footer
```

- The **title** is the server and the path you followed; click a piece of it to go back there.
- The **footer** lists only the keys that do something in the current context; errors and results appear there too.
- The table or the panel that has the **focus** has a heavier border (`f` or `Tab` moves it).

## Keys

`h` inside the program shows this list with the keys you actually have (they can be remapped, see
[Configuration](#configuration)). The defaults:

**Everywhere**

| Key | Action |
|---|---|
| `h` `?` | Help |
| `m` | Menu: the actions of the selected element and of the program that make sense now |
| `q` · `Ctrl+C` | Quit (`Ctrl+C` also while typing or inside a popup) |
| `1`–`5` · `[` `]` | Go to a tab · previous / next tab |
| `Backspace` `Esc` | Back (one step of the path) |
| `x` | Actions menu of the selected element |
| `b` | Group actions |
| `u` · `R` | Compose menu · rebuild and up |
| `D` | Clean-up tools |
| `E` · `a` | Shell in the container · attach to its main process |
| `w` | Open a published port in the browser |
| `t` | Log timestamps on / off |
| `O` | Connect to another server |
| `o` | Edit the configuration, the servers, the language or the theme |
| `Y` | Color theme |
| `M` | Mouse capture on / off |
| `Ctrl+L` | Redraw the screen |

**Tables**

| Key | Action |
|---|---|
| `↑` `↓` `j` `k` · `Ctrl+↑` `Ctrl+↓` | Move · move 10 rows |
| `Home` `End` `g` `G` | First / last row |
| `Enter` | Follow: show what belongs to the element (the containers of an image...) |
| `i` `s` `c` `v` `n` | Related images, services, containers, volumes, networks |
| `/` · `Tab` · `Esc` | Filter · change the field it looks in · remove the filter |
| `e` | Hide / show stopped containers and services |
| `Alt+1`–`Alt+9` · `Alt+0` | Sort by that column (again: descending, a third time: off) · remove the sorting |
| `H` | Choose the columns |
| `L` | Give the element a label |

**Detail panel**

| Key | Action |
|---|---|
| `,` `.` · `6`–`9` `0` | Previous / next view · go to a view |
| `d` | Next view |
| `f` `Tab` · `Esc` | Move the focus to the panel and back |
| `-` · `=` `+` | Make the panel smaller · bigger |
| `\` | Hide / show the panel |
| `PgUp` `PgDn` · `Home` `End` `g` `G` | Scroll · top / bottom (with the focus on the panel) |
| `←` `→` | Scroll long lines sideways |
| `/` · `n` `N` · `Alt+C` | Search the logs (with the focus) · next / previous match · case-sensitive on / off |
| `S` | Save the logs to a file |
| `T` | Show / hide the stderr lines |

**Menus and confirmations**: `↑` `↓` `j` `k` move, `Enter` chooses, `Esc` closes. In a confirmation `←` `→` `Tab`
move between Yes and No, `n` answers no; a destructive one starts on **No**, so a stray `Enter` never removes
anything.

**Container states** (STATUS column, `[ui] status = "icon"`): `>` running · `!` unhealthy · `?` health check
starting · `=` paused · `~` restarting · `o` created · `x` exited (with the code if it is not 0) · `X` dead.
`status = "text"` shows Docker's own text instead.

## Mouse

- Click a tab, a row, a view of the panel, an entry of a menu, Yes / No.
- Double-click a row: the same as `Enter`.
- Right-click a row: its actions menu. Right-click a column header: the columns menu.
- Click a column header to sort by it; drag its right edge to resize it.
- Click a piece of the title path to go back to it.
- Wheel: move in the table, scroll the panel or the help; over the panel title, change the view.
- Drag the border between table and panel to resize; drag the scrollbars.
- Click the filter to type in it; click the search bar or its arrows to step through the matches.

While the mouse is captured the terminal cannot select text: hold `Shift` while dragging, or press `M` to release
the mouse (and `M` again to take it back).

## Menus

| Key | Menu |
|---|---|
| `m` | **General menu**: first what can be done with the selected element, then the program's own actions (filter, columns, panel, theme, servers, settings, mouse, help, quit), each with its key. Start here if you do not know the keys. |
| `x` | **Element**: the related tabs, start / stop / restart / pause / remove, shell, attach, browser, Compose, group actions, tools, copy to the clipboard, filter by, label and your custom commands. Removing comes after the other actions. |
| `b` | **Group actions**: pick the group (Compose project, Compose service, visible containers), then the action. |
| `u` | **Compose**: up, rebuild, restart, recreate, down, edit the file. |
| `D` | **Clean-up**: prune containers, images, volumes, networks; build cache; `system prune -a`. |
| `O` | **Servers**: this machine and every server of `hosts.toml`; the current one is marked with `*`. |
| `o` | **Settings**: edit `hosts.toml` or `config.toml` in your editor (checked when you save), language, theme. |
| `Y` | **Theme**: the screen previews the theme under the cursor; Accept keeps it. |

## Remote servers

Connect with `--host <url>`, with `DOCKER_HOST`, or give the servers a name in `hosts.toml` (next to the
configuration file, or `--hosts <file>`; `o` opens it):

```toml
default = "prod"                   # optional: used when there is no --host

[hosts.local]                      # unix socket (the usual local daemon)
url = "unix:///var/run/docker.sock"

[hosts.lan]                        # plain TCP, no encryption: only on a network you trust
url = "tcp://192.168.1.20:2375"

[hosts.prod]                       # SSH: runs `docker system dial-stdio` on the server
url = "ssh://deploy@prod.example:2222"
description = "Production"
```

Then `bitacle-node --host prod`, or press **`O`** inside the program to switch server without restarting.
`bitacle-node --list-hosts` lists them.

| Scheme | Needs |
|---|---|
| `unix://` | access to the socket |
| `tcp://`, `http://` | a daemon listening on a port (not encrypted) |
| `ssh://` | the `ssh` client, a login without a password prompt (key or agent), the host already in `known_hosts`, and `docker` in the remote user's `PATH` |

TLS (`https://`, `DOCKER_TLS_VERIFY`) is not supported yet: use `ssh://` to reach a remote daemon securely.
The file holds only paths and URLs: a password in a URL is an error, and a private key readable by others is warned
about. With a remote daemon, custom commands still run on **this** machine, and only the Compose actions that do not
need the Compose files are offered (the files are on the other machine).

## Configuration

The file is `~/.config/bitacle-node/config.toml` (`$XDG_CONFIG_HOME`), or the one given with `--config`. You do not
need one: every option has a default. **Every option can also be given on the command line**, and the order of
priority is:

1. command line;
2. changes made inside the program (theme, panel size, sorting, columns...), remembered in
   `~/.local/state/bitacle-node/state.toml` (`--no-save` turns this off, `--reset-state` forgets them);
3. the configuration file;
4. the default.

```toml
hide_stopped = false
show_self = false        # show the container bitacle-node itself runs in
mouse = true
language = "ca"

[logs]
timestamps = false
tail = 200               # lines asked first
since = "10m"            # only newer logs; leave it out for all
timezone = "Europe/Madrid"            # default: $TZ, else UTC
timestamp_format = "%Y-%m-%d %H:%M:%S"
stderr = true
search_case_sensitive = false
dir = "/home/me/logs"    # where `S` saves them (default ~/.local/share/bitacle-node/logs)

[stats]
history = 60             # samples kept for the graphs
interval = 5             # seconds between reads of the table columns
detail_interval = 5      # seconds between reads of the panel graphs
table = true             # CPU / memory columns in the containers table

[ui]
status = "icon"          # or "text"
color = "auto"           # or "always", "never" (NO_COLOR is honoured)
autosave = true

[theme]
name = "nord"            # dark, light, mono, solarized-dark, solarized-light, dracula, nord, gruvbox-dark,
                         # gruvbox-light, monokai, one-dark, tokyo-night, catppuccin-mocha, catppuccin-latte,
                         # github-dark, github-light, ayu-dark, everforest, rose-pine, high-contrast
border_type = "rounded"  # or "plain", "double", "thick"
accent = "#88c0d0"       # any color of the theme: ANSI name, "#RRGGBB" or "reset"
# background, text, border, border_active, selected_fg/bg, tab_fg/bg, header, accent, running, healthy, starting,
# unhealthy, exited, exited_error, paused, restarting, created, dead, chart_cpu, chart_memory, ok, warn, error, dim,
# match_fg/bg, confirm_danger, confirm_warn, alert

[keys]
quit = "ctrl+x"          # any action: `--print-config` lists every action name and its key
help = "f1"

[[custom_commands]]
name = "Shell as root"
kinds = ["containers"]   # images, services, containers, volumes, networks
command = ["docker", "exec", "-it", "-u", "root", "{{id}}", "sh"]
attach = true            # needs the terminal: the interface is left while it runs
```

- On the command line: `--logs-tail 50`, `--stats-interval 2`, `--theme nord`, `--theme-accent cyan`,
  `--key quit=ctrl+x`, or any option with `--set logs.tail=50`. `bitacle-node --help` lists them all.
- Keys are written as `"q"`, `"R"`, `"ctrl+x"`, `"alt+c"`, `"f5"`, `"pgup"`... Two actions with the same key in the
  same context, or a key reserved by the program (arrows, `Enter`, `Esc`, digits...), are an error that says which.
- Custom commands are lists of arguments, never a shell line: a name with spaces or `;` is just a name.
- An invalid value keeps the default and is reported; unknown options are listed.

| File | What it holds | Who writes it |
|---|---|---|
| `~/.config/bitacle-node/config.toml` | the options above | you (`o` opens it in `$VISUAL`/`$EDITOR`) |
| `~/.config/bitacle-node/hosts.toml` | named servers | you (`o`) |
| `~/.local/state/bitacle-node/state.toml` | what you changed inside the program: theme, mouse, hidden stopped elements, timestamps, panel size, sorting, columns, labels | the program; safe to delete |
| `~/.local/share/bitacle-node/logs/` | the logs you saved with `S` | the program |

## Languages

`bitacle-node --list-languages` shows them: Bulgarian, Catalan, Czech, English, French, Galician, German, Greek,
Hungarian, Italian, Basque, Polish, Portuguese, Romanian and Spanish. The language comes from `--lang`, the
configuration (`language`, or `o` → Language), or `LC_ALL`/`LANG`; English is the fallback. To add or correct one,
see [i18n/README.md](i18n/README.md).

## Safety

Access to the Docker socket is equivalent to root access on the host, and so is this program. Therefore:

- every action that changes something asks for confirmation and says what else it affects (the containers that use
  an image, the Compose service that would bring a container back, a privileged container);
- destructive confirmations start on **No**, and the irreversible clean-ups ask twice;
- nothing runs through a shell: custom commands and Compose are run as argument lists;
- `hosts.toml` refuses passwords in URLs and warns about private keys readable by others;
- bitacle-node collects nothing and connects only to the Docker daemons you give it.

## Troubleshooting

| Problem | Solution |
|---|---|
| `permission denied` on `/var/run/docker.sock` | Add your user to the `docker` group (`sudo usermod -aG docker $USER`, then log in again), or use `--host`. |
| An `ssh://` server does not connect | Try `ssh user@host docker version`: it must work without asking anything. The reason is shown in the footer. |
| I cannot select text with the mouse | Hold `Shift` while dragging, or press `M`. |
| Odd symbols or no colors | Use a terminal with 256 colors and a UTF-8 locale; `--color never` or the `mono` theme for a plain one. |
| A key does nothing | Check `bitacle-node --print-config` under `[keys]`; keys typed with AltGr are accepted. Everything is also in the `m` menu. |
| `w` says there is no published port | The container publishes no TCP port to the host (`docker port <name>` is empty). |

## Development

```sh
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test               # in-memory fixtures: no Docker needed
```

The code is organised as pure logic (state, navigation, menus, parsing: everything tested without a terminal or a
daemon) around a thin layer that talks to Docker (`bollard`) and draws (`ratatui`). Texts are
[Fluent](https://projectfluent.org) files in `i18n/`. The demo is recorded with [VHS](https://github.com/charmbracelet/vhs)
from `demo.tape`. Changes are listed in [CHANGELOG.md](CHANGELOG.md).

Bug reports and translation fixes are welcome in the [issues](https://github.com/orix22/bitacle-node/issues).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this work by you, as
defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
