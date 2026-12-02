use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::RotationEntry;
use wallpaper_engine_model::RotationInterval;

/// One step of a [`crate::api::RotationObject`]: a playlist plus
/// its dwell time.
#[derive(Debug, Clone, async_graphql::SimpleObject)]
pub struct RotationEntryObject {
    /// The playlist to show for this step.
    pub playlist: PlaylistId,
    /// How long the playlist stays active.
    pub duration: RotationInterval,
}

impl From<&RotationEntry> for RotationEntryObject {
    fn from(entry: &RotationEntry) -> Self {
        Self {
            playlist: entry.playlist.clone(),
            duration: entry.duration,
        }
    }
}
