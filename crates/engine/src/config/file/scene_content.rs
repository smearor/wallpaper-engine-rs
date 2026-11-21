use serde::Deserialize;
use serde::Serialize;

/// `content` table of a scene.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct SceneContentFile {
    /// Fixed playlist reference.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playlist: Option<String>,
    /// Rotation reference.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation: Option<String>,
}
