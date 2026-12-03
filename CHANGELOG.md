# Changelog

All notable changes are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/) and the
project follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.0] - 2026-12-03

First public version.

### Added

- Five linked tables: images, Compose services, containers, volumes and networks, with jumps to the related elements
  and a clickable path to go back.
- Detail panel with views per kind: inspect, logs, statistics graphs, processes, image history, volume usage,
  Compose configuration and project logs.
- Logs: live follow, search, case switch, timestamps with time zone and format, stderr filter, save to a file.
- Container actions (start, stop, restart, pause, resume, remove, shell, attach, open in the browser), group actions
  on a Compose project, a service or the visible containers, Compose commands and editing of the Compose file.
- Clean-up tools (prune of containers, images, volumes, networks and build cache, `system prune`) with the space to
  be freed.
- Custom commands with placeholders.
- Remote daemons over SSH, TCP, HTTP and Unix sockets; named servers in `hosts.toml` and a menu to switch
  server at run time.
- General menu (`m`) with the actions that make sense in the current context, and a footer that shows only the keys
  that do something now.
- Filter, sorting, configurable and resizable columns, labels, hidden stopped elements.
- Full mouse support.
- 20 color themes with live preview, and every color configurable.
- Configuration file, a command-line option for every setting, remembered state, remappable keys.
- 15 languages.

### Known limitations

- No TLS (`https://`, `DOCKER_TLS_VERIFY`): use `ssh://` for remote daemons.
- Linux only.

[Unreleased]: https://github.com/orix22/bitacle-node/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/orix22/bitacle-node/releases/tag/v0.1.0
