//! `RotationEntryObject` - one `PlaylistRotation` step (`playlist` +
//! `duration`), decoding to the model type.

use serde::Deserialize;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::RotationEntry;
use wallpaper_engine_model::RotationInterval;

/// The GraphQL `RotationEntryObject`: the playlist to show for this
/// step and how long it stays active.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RotationEntryObject {
    /// The playlist to show for this step.
    pub playlist: PlaylistId,
    /// How long the playlist stays active.
    pub duration: RotationInterval,
}

impl From<RotationEntryObject> for RotationEntry {
    fn from(object: RotationEntryObject) -> Self {
        RotationEntry {
            playlist: object.playlist,
            duration: object.duration,
        }
    }
}
