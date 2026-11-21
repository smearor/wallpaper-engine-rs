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

### Changed

### Fixed

### Infrastructure
