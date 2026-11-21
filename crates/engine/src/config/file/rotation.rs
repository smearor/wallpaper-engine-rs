use crate::config::file::rotation_entry::RotationEntryFile;
use serde::Deserialize;
use serde::Serialize;
use wallpaper_engine_model::TransitionKind;

/// One `[[rotations]]` table.
#[derive(Debug, Serialize, Deserialize)]
pub struct RotationFile {
    /// Rotation name.
    pub name: String,
    /// Transition played on every switch.
    #[serde(default)]
    pub transition: TransitionKind,
    /// Cycle steps.
    #[serde(default)]
    pub entries: Vec<RotationEntryFile>,
}
