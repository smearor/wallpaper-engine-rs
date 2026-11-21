use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Degrees;

/// `orientation` table of a scene.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct OrientationFile {
    /// Seat/table-side binding - accepts table-side names
    /// (`bottom`, `left`, `top`, `right`) and cardinal aliases
    /// (`south`, `west`, `north`, `east`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seat: Option<String>,
    /// Absolute angle in degrees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub degrees: Option<Degrees>,
}
