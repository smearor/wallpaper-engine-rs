use crate::config::file::orientation::OrientationFile;
use crate::config::file::scene_content::SceneContentFile;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_layer::LayerConfig;
use wallpaper_engine_model::Transition;

/// One `[[scenes]]` table.
#[derive(Debug, Serialize, Deserialize)]
pub struct SceneFile {
    /// Scene name (also its id).
    pub name: String,
    /// What the scene plays.
    pub content: SceneContentFile,
    /// Content orientation.
    #[serde(default)]
    pub orientation: OrientationFile,
    /// Item transition.
    #[serde(default)]
    pub transition: Transition,
    /// Per-scene layer overrides (flattened keys).
    #[serde(flatten)]
    pub layer: LayerConfig,
}
