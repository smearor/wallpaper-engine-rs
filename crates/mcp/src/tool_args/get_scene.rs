//! `GetSceneArgs` - arguments for the `a scene by id` tool.

use schemars::JsonSchema;
use serde::Deserialize;
use wallpaper_engine_model::SceneId;

/// Arguments for the `a scene by id` tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct GetSceneArgs {
    /// The target id.
    pub id: SceneId,
}
