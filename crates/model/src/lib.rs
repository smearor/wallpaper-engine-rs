//! # wallpaper-engine-model
//!
//! Strict domain model of the `wallpaper-engine` daemon.
//!
//! Everything that can be observed or commanded lives here as newtypes
//! and enums with explicit semantics: [`WallpaperSource`], [`Playlist`],
//! [`Scene`], [`WallpaperCommand`], [`DomainEvent`] and
//! [`WallpaperSnapshot`]. The crate is free of GUI, compositor and
//! transport dependencies - `serde` is unconditional, while
//! `async-graphql`, `schemars` and `zvariant` bindings sit behind
//! same-named features. Technical primitives (`Seat`, `Rotation`,
//! `LayerConfig`, `Vec2`, `Millimeters`) come from `smearor-commons`;
//! semantic wrappers live here.
//!
//! ## Layers
//!
//! ```text
//! ┌─────────────────────────────────────────────────────┐
//! │ wallpaper-engine-{graphql,dbus,mcp,gtk}  (adapters) │
//! ├─────────────────────────────────────────────────────┤
//! │ wallpaper-engine-runtime      (handle, channels)    │
//! ├─────────────────────────────────────────────────────┤
//! │ wallpaper-engine-engine       (state machine)       │
//! ├─────────────────────────────────────────────────────┤
//! │ wallpaper-engine-model        (this crate)          │
//! └─────────────────────────────────────────────────────┘
//! ```

mod command;
mod effect;
mod error;
mod event;
mod interaction;
mod playback;
mod playlist;
mod scene;
mod snapshot;
mod wallpaper;

pub use command::WallpaperCommand;
pub use effect::EffectName;
pub use effect::EffectParams;
pub use error::ModelError;
pub use event::DomainEvent;
pub use interaction::FieldName;
pub use interaction::InteractionEvent;
pub use interaction::InteractionKind;
pub use interaction::PatternName;
pub use interaction::SpellName;
pub use playback::FitMode;
pub use playback::LifecycleState;
pub use playback::PlaybackState;
pub use playback::Transition;
pub use playback::TransitionDuration;
pub use playback::TransitionKind;
pub use playback::Volume;
pub use playlist::PlayOrder;
pub use playlist::Playlist;
pub use playlist::PlaylistId;
pub use playlist::PlaylistKind;
pub use playlist::PlaylistName;
pub use playlist::PlaylistRotation;
pub use playlist::RepeatMode;
pub use playlist::RotationEntry;
pub use playlist::RotationInterval;
pub use playlist::RotationName;
pub use scene::Scene;
pub use scene::SceneContent;
pub use scene::SceneId;
pub use scene::SceneName;
pub use scene::SceneOrientation;
/// The layer-shell vocabulary re-exported for consumers - sources
/// like `PhotoBook` carry an optional `SmearorLayer` pick.
pub use smearor_commons_layer::SmearorLayer;
pub use snapshot::WallpaperSnapshot;
pub use wallpaper::ApplicationRef;
pub use wallpaper::ImagePath;
pub use wallpaper::ItemDuration;
pub use wallpaper::MenuRef;
pub use wallpaper::PhotoBookFolder;
pub use wallpaper::PhotoBookProfile;
pub use wallpaper::PlaylistItem;
pub use wallpaper::VideoPath;
pub use wallpaper::WallpaperId;
pub use wallpaper::WallpaperSource;
