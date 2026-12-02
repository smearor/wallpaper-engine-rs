//! `SetSceneArgs` - arguments for the `switch the active scene` tool.

use schemars::JsonSchema;
use serde::Deserialize;
use wallpaper_engine_model::SceneId;

/// Arguments for the `switch the active scene` tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetSceneArgs {
    /// The target id.
    pub id: SceneId,
}
