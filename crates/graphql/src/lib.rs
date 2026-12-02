//! GraphQL interface of the wallpaper engine daemon.
//!
//! Exposes the [`WallpaperRuntime`](wallpaper_engine_runtime)
//! through `async-graphql` + `axum`:
//!
//! - **queries** - the current snapshot and the configured
//!   playlists/rotations/scenes,
//! - **mutations** - every `WallpaperCommand` 1:1, confirmed through
//!   `WallpaperHandle::send_confirmed` and answered with
//!   [`api::Applied`] (the emitted event plus the post-application
//!   snapshot),
//! - **subscriptions** - `wallpaperEvents` (broadcast domain events,
//!   lagging receivers get a synthetic `LAGGED` marker) and
//!   `stateChanged` (watch snapshots, current state first).
//!
//! Serve via [`serve`]/[`spawn`]; [`schema::build_schema`] wires the
//! schema to a runtime handle for tests.

pub mod api;
pub mod schema;
mod serve;

pub use schema::WallpaperSchema;
pub use schema::build_schema;
pub use serve::serve;
pub use serve::spawn;
