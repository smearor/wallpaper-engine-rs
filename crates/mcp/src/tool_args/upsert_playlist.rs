//! `UpsertPlaylistArgs` - arguments for the `upsert_playlist` tool.

use schemars::JsonSchema;
use serde::Deserialize;
use wallpaper_engine_model::Playlist;

/// Arguments for the `upsert_playlist` tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct UpsertPlaylistArgs {
    /// The full playlist definition (id derived from `name`).
    pub playlist: Playlist,
}
