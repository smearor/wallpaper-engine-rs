//! Typed remote client for the wallpaper-engine daemon's GraphQL
//! API (WALLPAPER_ENGINE.md Phase 4.4).
//!
//! [`WallpaperClient`] covers the full schema surface: all queries,
//! all mutations (each returning the confirmed [`Applied`] event +
//! post-application [`Snapshot`]) and both subscriptions
//! (`wallpaperEvents`, `stateChanged`). Queries and mutations POST
//! over `reqwest`; subscriptions run the `graphql-transport-ws`
//! protocol on a raw `tokio-tungstenite` socket through
//! `graphql-ws-client` - the same transport base as
//! `tangible-objects-client`.
//!
//! Decoding goes through serde into `wire` mirror structs and on
//! into model types (documents are `serde_json`-mapped strings, not
//! cynic - cynic's enum derive would repoint the model's `lowercase`
//! serde at `SCREAMING_SNAKE` under workspace feature unification
//! and silently change the D-Bus/MCP wire formats). Where the wire
//! is a projection - `Snapshot`/`Scene` have no `layer` - the client
//! returns its own view types rather than fabricating model data.
//!
//! # Quickstart
//!
//! ```no_run
//! use wallpaper_engine_client::Endpoint;
//! use wallpaper_engine_client::WallpaperClient;
//! use wallpaper_engine_client::ClientError;
//!
//! # async fn example() -> Result<(), ClientError> {
//! let client = WallpaperClient::new(Endpoint::default());
//! let snapshot = client.current().await?;
//! println!("active scene: {}", snapshot.active_scene.as_str());
//! # Ok(())
//! # }
//! ```

mod applied;
mod client;
mod connection;
mod documents;
mod driven_stream;
mod endpoint;
mod error;
mod event;
mod input;
mod operation;
mod scene;
mod snapshot;
mod subscription;
mod wire;

pub use applied::Applied;
pub use client::WallpaperClient;
pub use endpoint::Endpoint;
pub use error::ClientError;
pub use event::WallpaperEvent;
pub use scene::Scene;
pub use snapshot::Snapshot;
/// Model types consumed and returned by the client - re-exported so
/// callers don't need a second `wallpaper-engine-model` dependency.
pub use wallpaper_engine_model as model;
/// The `EventKind` filter/payload vocabulary for `wallpaper_events`.
pub use wire::EventKind;
