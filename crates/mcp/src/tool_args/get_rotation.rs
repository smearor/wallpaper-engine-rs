//! `GetRotationArgs` - arguments for the `a rotation by name` tool.

use schemars::JsonSchema;
use serde::Deserialize;
use wallpaper_engine_model::RotationName;

/// Arguments for the `a rotation by name` tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct GetRotationArgs {
    /// The target name.
    pub name: RotationName,
}
