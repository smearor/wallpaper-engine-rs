//! `RemovePlaylistArgs` - arguments for the `remove a playlist` tool.

use schemars::JsonSchema;
use serde::Deserialize;
use wallpaper_engine_model::PlaylistId;

/// Arguments for the `remove a playlist` tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct RemovePlaylistArgs {
    /// The target id.
    pub id: PlaylistId,
}
