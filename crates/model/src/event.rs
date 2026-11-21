use crate::FitMode;
use crate::InteractionKind;
use crate::LifecycleState;
use crate::PlaybackState;
use crate::PlaylistId;
use crate::SceneId;
use crate::SceneOrientation;
use crate::TransitionKind;
use crate::Volume;
use crate::WallpaperId;
use serde::Deserialize;
use serde::Serialize;

/// State change emitted by the engine after an applied command.
///
/// Subscribers (GraphQL subscriptions, D-Bus signals, GUI sync)
/// consume these to track state; a rejected command emits nothing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum DomainEvent {
    /// The active wallpaper item changed.
    WallpaperChanged {
        /// The now-active item.
        wallpaper: WallpaperId,
    },
    /// The active playlist changed (manually or via rotation).
    PlaylistChanged {
        /// The now-active playlist.
        playlist: PlaylistId,
        /// Whether a `PlaylistRotation` caused the switch.
        via_rotation: bool,
    },
    /// The active scene changed.
    SceneChanged {
        /// The now-active scene.
        scene: SceneId,
    },
    /// The playback state changed.
    PlaybackChanged {
        /// The new playback state.
        state: PlaybackState,
    },
    /// The content orientation changed.
    OrientationChanged {
        /// The new orientation.
        orientation: SceneOrientation,
    },
    /// Surface visibility changed.
    VisibilityChanged {
        /// Whether the surface is now visible.
        visible: bool,
    },
    /// The lifecycle changed (suspend/resume).
    LifecycleChanged {
        /// The new lifecycle state.
        state: LifecycleState,
    },
    /// The playback volume changed.
    VolumeChanged {
        /// The new volume.
        volume: Volume,
    },
    /// The image fit mode changed.
    FitModeChanged {
        /// The new fit mode.
        fit: FitMode,
    },
    /// The item transition kind changed.
    TransitionChanged {
        /// The new transition kind.
        transition: TransitionKind,
    },
    /// Effect parameters changed.
    EffectParamsChanged {
        /// The playlist whose effect items were re-parameterized.
        playlist: PlaylistId,
    },
    /// An interaction was dispatched to the effects.
    InteractionDispatched {
        /// Which interaction kind was dispatched.
        event: InteractionKind,
    },
    /// A playlist was created or updated.
    PlaylistDefined {
        /// The affected playlist.
        playlist: PlaylistId,
    },
    /// A playlist was removed.
    PlaylistRemoved {
        /// The removed playlist.
        playlist: PlaylistId,
    },
    /// A scene was created or updated.
    SceneDefined {
        /// The affected scene.
        scene: SceneId,
    },
    /// A scene was removed.
    SceneRemoved {
        /// The removed scene.
        scene: SceneId,
    },
    /// The configuration was persisted to disk.
    ConfigSaved,
    /// The configuration was reloaded from disk.
    ConfigReloaded,
}
