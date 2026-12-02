use crate::api::SnapshotObject;
use crate::api::WallpaperEvent;
use wallpaper_engine_runtime::Confirmed;

/// The result of a confirmed mutation: the domain event that fired
/// (`None` for a no-op command that applied without emitting) plus
/// the snapshot published for the same application.
#[derive(Debug, Clone, async_graphql::SimpleObject)]
pub struct Applied {
    /// The confirming domain event - `None` when the command
    /// applied without emitting.
    pub event: Option<WallpaperEvent>,
    /// The post-application snapshot.
    pub snapshot: SnapshotObject,
}

impl From<Confirmed> for Applied {
    fn from(confirmed: Confirmed) -> Self {
        Self {
            event: confirmed.event.as_ref().map(WallpaperEvent::from),
            snapshot: SnapshotObject::from(&confirmed.snapshot),
        }
    }
}
