use crate::PlaylistId;
use crate::RotationInterval;
use serde::Deserialize;
use serde::Serialize;

/// One rotation step: a playlist plus its dwell time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct RotationEntry {
    /// The playlist to show for this step.
    pub playlist: PlaylistId,
    /// How long the playlist stays active before the rotation
    /// advances to the next entry.
    pub duration: RotationInterval,
}
