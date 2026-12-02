//! `SelectArgs` - arguments for the `jump to an item` tool.

use schemars::JsonSchema;
use serde::Deserialize;
use wallpaper_engine_model::WallpaperId;

/// Arguments for the `jump to an item` tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SelectArgs {
    /// The target id.
    pub id: WallpaperId,
}
