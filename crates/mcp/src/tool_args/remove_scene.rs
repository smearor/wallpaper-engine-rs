//! `RemoveSceneArgs` - arguments for the `remove a scene` tool.

use schemars::JsonSchema;
use serde::Deserialize;
use wallpaper_engine_model::SceneId;

/// Arguments for the `remove a scene` tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct RemoveSceneArgs {
    /// The target id.
    pub id: SceneId,
}
