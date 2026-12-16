//! Wire layer - serde `Deserialize` mirrors of the schema's `*Object`
//! output types plus `TryFrom`/`From` conversions into model types
//! (or the crate's public view types where the wire is a projection).
//!
//! Scalar newtypes (`WallpaperId`, `ItemDuration`, `Volume`, ...)
//! decode directly: `async_graphql::scalar!` on the server reuses
//! their serde representation, so the wire form is the serde form.
//! Only enums differ - GraphQL uses `SCREAMING_SNAKE_CASE` where the
//! model serde uses `lowercase` - which [`Screaming`] adapts without
//! touching the model's serde impls.

mod applied;
mod content;
mod effect_source;
mod event_kind;
mod item;
mod orientation;
mod photo_book_source;
mod playlist;
mod rotation;
mod rotation_entry;
mod scene;
mod screaming;
mod seat;
mod snapshot;
mod source;
mod transition;

pub(crate) use applied::AppliedObject;
pub(crate) use content::ContentObject;
pub(crate) use effect_source::EffectSourceObject;
pub use event_kind::EventKind;
pub(crate) use item::ItemObject;
pub use orientation::OrientationObject;
pub(crate) use photo_book_source::PhotoBookSourceObject;
pub(crate) use playlist::PlaylistObject;
pub(crate) use rotation::RotationObject;
pub(crate) use rotation_entry::RotationEntryObject;
pub(crate) use scene::SceneObject;
pub use screaming::Screaming;
pub use seat::SeatObject;
pub(crate) use snapshot::SnapshotObject;
pub(crate) use source::SourceObject;
pub(crate) use transition::TransitionObject;
