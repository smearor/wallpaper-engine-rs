use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_model::WallpaperSnapshot;

/// Result of [`crate::WallpaperHandle::send_confirmed`]: the
/// confirming event plus the snapshot published right after it.
#[derive(Debug, Clone)]
pub struct Confirmed {
    /// The first event matching the caller's predicate.
    pub event: DomainEvent,
    /// The snapshot published for the same command application.
    pub snapshot: WallpaperSnapshot,
}
