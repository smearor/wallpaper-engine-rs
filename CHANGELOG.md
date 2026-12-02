# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Concept paper for the wallpaper engine: `concepts/planned/WALLPAPER_ENGINE.md` (daemon architecture with GraphQL/D-Bus/MCP interfaces, layer-shell `Bottom` renderer, playlists/scenes/rotation domain model, effects and Smearor-ecosystem interactions, phased plan with Gantt diagram)
- Phase 1 implementation (workspace foundation):
  - Cargo workspace (resolver 3, Edition 2024, MSRV 1.98) with shared `workspace.package`/`workspace.dependencies`
  - `wallpaper-engine-model` crate: strict domain types for wallpapers, playlists, scenes, playback, interactions, `WallpaperCommand`/`DomainEvent`/`WallpaperSnapshot`, serde support, feature-gated wire bindings (`async-graphql`, `schemars`, `zvariant`)
  - `wallpaper-engine-engine` crate: headless deterministic state machine with TOML config loading/validation, playlist manager (sequential/shuffle with injected seed, repeat modes), scene manager, playback controller, rotation scheduler
  - Injected `Instant` timing and seeded shuffle for deterministic tests; suspend/resume lifecycle support
  - Integration tests and TOML fixtures covering config validation, playback traversal, tick advancement, rotation switching, CRUD and error paths
- Phase 2 implementation (daemon runtime + GTK renderer):
  - `WallpaperSnapshot` carries renderer state: `current_item`/`next_item` (prefetch hint), full `Transition`, `orientation`, `fit_mode`, `layer`; `PlaybackController::peek_next` exposes the upcoming item without advancing
  - `TransitionDuration` newtype wrapping `Duration` (ms wire format, zero allowed for instant cuts), replacing the raw `duration_ms: u64`
  - `wallpaper-engine-runtime` crate: `WallpaperRuntime` + `WallpaperHandle` - single command path (`mpsc` 64), domain events (`broadcast` 256), snapshot `watch`, `notify_item_ended`, deadline-driven select loop with suspend-frozen timing, `send_confirmed` for interface confirmations; paused-time Tokio tests
  - `wallpaper-engine-gtk` crate: `run_gui`/`GuiOptions`, layer-shell `Bottom` surface with empty input region and regular-window fallback, `RotationHost` on `smearor-wrot-rotation`'s `RotationWidget`, `ImageRenderer` with background-thread prefetch cache, `TransitionLayer` on `gtk4::Stack` (crossfade/slide/rotate, two-phase fade-through-black), `WallpaperSync` reconciling snapshots including suspend teardown and resume rebuild
  - `wallpaper-engine-daemon` crate: `wallpaperd` binary - clap flags (`--config`, `--headless`, `--hidden`, `--window`, layer overrides, `--seed`), `LayerConfig::merge` for CLI-over-config, miette error paths, engine runtime on a Tokio thread + GTK on the main thread
- Phase 3 implementation (GPU video path):
  - `wallpaper-engine-model`: `gtk4` feature gate with `From<FitMode> for ContentFit` and `From<TransitionKind> for StackTransitionType` conversions (commons convention: pure core, feature-gated bindings); `From<SceneOrientation> for Rotation`
  - `VideoRenderer` (`crates/gtk`): `gtk4::MediaFile` streams GPU-end-to-end (VA-API/dmabuf decode into GSK GL textures, no CPU roundtrip); `loop_item` → `MediaStream::set_loop`, `ended` → `notify_item_ended` engine advance, stream errors warn and skip to the next item; `set_volume`/`set_playback` (`Stopped` rewinds), single-entry `MediaFile` prefetch cache; suspend drops the stream with the surface, resume restarts the item
  - `WallpaperSync` dispatches `WallpaperSource` variants to image/video renderers and applies `volume`/`playback` diffs; shared `expand_tilde` helper
- Phase 4 implementation (interface layer - GraphQL, D-Bus, MCP, typed client):
  - Command confirmation reworked into an ack-envelope: `send_command`/`try_send_command` wrap the command with a `oneshot` ack the runtime sends after `apply`+`publish`; `send_confirmed` additionally matches the confirming `DomainEvent`; `DispatchError::Rejected` distinguishes engine rejection from channel failure; `Confirmed.event` is `Option` (no-op commands emit nothing)
  - `WallpaperSnapshot` gained `playlists`/`rotations`/`scenes` lists for queries and command pre-validation
  - `wallpaper-engine-graphql` crate: full query/mutation surface over all `WallpaperCommand`s with pre-validation and event matchers, `wallpaperEvents` (kind filter, `LAGGED` gap marker) and `stateChanged` (snapshot first, then every publish) subscriptions, flattened wire objects under `api/` (`layer` stays off the wire), axum server (`GET /` GraphiQL, POST+WS `/graphql`), committed `schema.graphql` plus `export_schema` binary, in-process tests
  - `wallpaper-engine-dbus` crate: `io.wallpaper.Engine` on the session bus - methods per command, property reads, `*Changed` signals, seat `(s d)` tuples with NaN offset, `a{sv}`↔JSON bridge for params/objects; tested end-to-end against a private `dbus-daemon`
  - `wallpaper-engine-mcp` crate: `rmcp` server (`wallpaper-mcp` binary on stdio + `spawn_http` on `/mcp` with allowed-hosts), ~24 tools mirroring the command set returning `{event, snapshot}`, `wallpaper://` resources (`current`, `playlists`, `playlist/<id>`, `scenes`, `scene/<id>`), `list`/`read`/`subscribe` forwarding `DomainEvent`s as `resources/updated` notifications
  - `wallpaper-engine-client` crate: typed remote client - `reqwest` POST for queries/mutations, `graphql-transport-ws` over `tokio-tungstenite` + `graphql-ws-client` for subscriptions (same transport base as `tangible-objects-client`); `serde_json` document mapping with a generic `Screaming<T>` adapter bridging GraphQL `SCREAMING_SNAKE` enums to the model's `lowercase` serde; model types out (`Playlist`, `PlaylistItem`, `DomainEvent`, ...), view types where the wire is a projection (`Snapshot`/`Scene` have no `layer`); `DrivenStream` spawns the connection actor so sockets are driven independently of consumer polling
  - `wallpaperd` flags: `--graphql-listen`, `--dbus`, `--mcp-listen`

### Changed

### Fixed

### Infrastructure
