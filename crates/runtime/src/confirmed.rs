use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_model::WallpaperSnapshot;

/// Result of [`crate::WallpaperHandle::send_confirmed`]: the
/// confirming event plus the snapshot published right after it.
#[derive(Debug, Clone)]
pub struct Confirmed {
    /// The first event matching the caller's predicate - `None` when
    /// the command applied without emitting (e.g. a no-op
    /// `SetRotation`, an unchanged `SetOrientation`).
    pub event: Option<DomainEvent>,
    /// The snapshot published for the same command application.
    pub snapshot: WallpaperSnapshot,
}
