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

### Changed

### Fixed

### Infrastructure
