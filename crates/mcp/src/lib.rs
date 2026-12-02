//! MCP interface of the wallpaper engine daemon.
//!
//! Wraps a [`WallpaperHandle`](wallpaper_engine_runtime::WallpaperHandle)
//! as an `rmcp` server: one tool per `WallpaperCommand` (confirmed
//! through `send_confirmed`, returning the applied event plus the
//! post-application snapshot as pretty JSON) plus read-only
//! resources under `wallpaper://` (current snapshot, playlists,
//! scenes, rotations). `resources/updated` notifications are pushed
//! for every [`DomainEvent`](wallpaper_engine_model::DomainEvent)-
//! invalidated URI.
//!
//! [`serve_stdio`] speaks MCP on stdin/stdout for local agents;
//! [`serve_http`]/[`spawn_http`] serve the streamable-HTTP endpoint
//! on `/mcp` for remote agents.

mod serve;
mod server;
mod tool_args;

pub use serve::serve_http;
pub use serve::serve_stdio;
pub use serve::spawn_http;
pub use server::WallpaperMcp;
