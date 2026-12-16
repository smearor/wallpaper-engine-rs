# wallpaperd

[![Rust Edition](https://img.shields.io/badge/rust-2024-f5b700.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![License](https://img.shields.io/badge/license-MIT-89fc00.svg)](LICENSE.md)

Session-scoped wallpaper engine daemon.

## Overview

`wallpaperd` owns the wallpaper engine behind a `WallpaperRuntime` and renders the wallpaper via the GTK renderer. The interface servers (GraphQL, D-Bus, MCP) attach to the `WallpaperHandle`.

- **External wallpapers**: `application` and `photoBook` playlist items are supervised through the shared `process-managerd` session-bus interface; `photoBook` items drive a `photo-bookd` via its GraphQL endpoint (`--photo-book-endpoint`), spawning a `--headless` instance through the process manager when unreachable
- **Headless**: `--headless` skips the renderer entirely - the engine keeps serving interfaces
- **Config**: `$XDG_CONFIG_HOME/wallpaper-engine/config.toml`
- **Shutdown**: `SIGTERM`/`SIGINT` stop the runtime gracefully (`STOPPING=1` under systemd)

## Usage

```
wallpaperd [--config <path>] [--headless] [--hidden] [--window] [--layer <layer>]
           [--namespace <name>] [--monitor <index>] [--exclusive-zone <px>] [--seed <n>]
           [--graphql-listen [<addr>]] [--dbus] [--mcp-listen [<addr>]]
           [--photo-book-endpoint <url>]
```

## systemd

```sh
wallpaperd service install --now
systemctl --user status wallpaperd
```

## License

MIT
