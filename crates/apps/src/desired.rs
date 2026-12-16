//! `Desired` - the external surface a snapshot demands, if any.

use crate::ApplicationSpec;
use crate::PhotoBookSpec;
use wallpaper_engine_model::LifecycleState;
use wallpaper_engine_model::WallpaperSnapshot;
use wallpaper_engine_model::WallpaperSource;

/// The externally rendered surface the current engine state wants
/// on screen. `PartialEq` drives the supervisor's change detection:
/// a different item or a different spec re-reconciles.
#[derive(Debug, Clone, PartialEq)]
pub enum Desired {
    /// An external application item.
    Application(ApplicationSpec),
    /// A photo-book item.
    PhotoBook(PhotoBookSpec),
}

impl Desired {
    /// Maps the snapshot's current item to the demanded external
    /// surface - `None` for internally rendered sources and whenever
    /// external surfaces should be down (engine suspended or the
    /// wallpaper hidden).
    pub fn from_snapshot(snapshot: &WallpaperSnapshot) -> Option<Self> {
        if snapshot.lifecycle != LifecycleState::Running || !snapshot.visible {
            return None;
        }
        match &snapshot.current_item.as_ref()?.source {
            WallpaperSource::Application { app, args } => Some(Self::Application(ApplicationSpec {
                app: app.clone(),
                args: args.clone(),
            })),
            WallpaperSource::PhotoBook { profile, image_folder, layer } => Some(Self::PhotoBook(PhotoBookSpec {
                profile: profile.clone(),
                image_folder: image_folder.clone(),
                layer: *layer,
            })),
            _ => None,
        }
    }
}
