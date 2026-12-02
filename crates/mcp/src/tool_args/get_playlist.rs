//! `GetPlaylistArgs` - arguments for the `a playlist by id` tool.

use schemars::JsonSchema;
use serde::Deserialize;
use wallpaper_engine_model::PlaylistId;

/// Arguments for the `a playlist by id` tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct GetPlaylistArgs {
    /// The target id.
    pub id: PlaylistId,
}
