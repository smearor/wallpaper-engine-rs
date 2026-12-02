//! `SetPlaylistArgs` - arguments for the `switch the active playlist` tool.

use schemars::JsonSchema;
use serde::Deserialize;
use wallpaper_engine_model::PlaylistId;

/// Arguments for the `switch the active playlist` tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetPlaylistArgs {
    /// The target id.
    pub id: PlaylistId,
}
