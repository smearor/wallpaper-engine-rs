//! `SetRotationArgs` - arguments for the `set_rotation` tool.

use schemars::JsonSchema;
use serde::Deserialize;
use wallpaper_engine_model::RotationName;

/// Arguments for the `set_rotation` tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetRotationArgs {
    /// The rotation to start or stop.
    pub name: RotationName,
    /// `true` starts cycling, `false` freezes on the current
    /// playlist.
    pub enabled: bool,
}
