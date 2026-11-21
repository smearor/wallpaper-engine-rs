use serde::Deserialize;
use serde::Serialize;

/// One rotation entry.
#[derive(Debug, Serialize, Deserialize)]
pub struct RotationEntryFile {
    /// Referenced playlist name.
    pub playlist: String,
    /// Dwell time in seconds.
    pub duration_s: u64,
}
