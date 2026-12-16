//! Wire projections and the confirmed-dispatch adapter shared by
//! the schema roots.

mod applied;
mod content_object;
mod dispatch;
mod effect_source_object;
mod event_kind;
mod item_object;
mod orientation_object;
mod photo_book_source_object;
mod playlist_object;
mod rotation_entry_object;
mod rotation_object;
mod scene_object;
mod snapshot_object;
mod source_object;
mod wallpaper_event;

pub use applied::Applied;
pub use content_object::ContentObject;
pub use dispatch::dispatch;
pub use effect_source_object::EffectSourceObject;
pub use event_kind::EventKind;
pub use item_object::ItemObject;
pub use orientation_object::OrientationObject;
pub use photo_book_source_object::PhotoBookSourceObject;
pub use playlist_object::PlaylistObject;
pub use rotation_entry_object::RotationEntryObject;
pub use rotation_object::RotationObject;
pub use scene_object::SceneObject;
pub use snapshot_object::SnapshotObject;
pub use source_object::SourceObject;
pub use wallpaper_event::WallpaperEvent;
