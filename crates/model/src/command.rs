use crate::EffectParams;
use crate::FitMode;
use crate::Playlist;
use crate::PlaylistId;
use crate::RotationName;
use crate::Scene;
use crate::SceneId;
use crate::SceneOrientation;
use crate::TransitionKind;
use crate::Volume;
use crate::WallpaperId;
use serde::Deserialize;
use serde::Serialize;

/// Every mutation of wallpaper state, independent of its source.
///
/// GUI gestures, GraphQL mutations, D-Bus calls, MCP tools, the
/// interaction adapter and the engine's own clock all resolve to
/// these commands and are applied through the single runtime
/// command channel - interface parity is guaranteed by
/// construction. Rejections surface as `EngineError`; a rejected
/// command emits no event.
// No wire-schema derives: `UpsertScene` embeds `Scene`, which
// transitively contains `LayerConfig` without schemars/zvariant
// support - adapters map commands in Phase 4.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WallpaperCommand {
    /// Start or resume playback.
    Play,
    /// Pause playback.
    Pause,
    /// Stop playback; `Play` restarts at the first item.
    Stop,
    /// Next item in the active playlist.
    Next,
    /// Previous item in the active playlist.
    Previous,
    /// Jump directly to an item of the active playlist.
    Select(WallpaperId),
    /// Activate a scene.
    SetScene(SceneId),
    /// Switch the active playlist (manual override; leaves any
    /// rotation the scene configured).
    SetPlaylist(PlaylistId),
    /// Activate or deactivate a named playlist rotation.
    SetRotation {
        /// The rotation to control.
        name: RotationName,
        /// `true` activates it from the first entry, `false`
        /// freezes the rotation on the current playlist.
        enabled: bool,
    },
    /// Set the content orientation (seat-bound or absolute angle).
    SetOrientation(SceneOrientation),
    /// Show or hide the wallpaper surface (unmap only - the engine
    /// keeps running).
    SetVisible(bool),
    /// Suspend the engine: ticks, decoding and rendering stop, the
    /// layer-shell surface is torn down; the daemon keeps running.
    Suspend,
    /// Resume the engine: rebuild the surface, continue playback
    /// and ticks.
    Resume,
    /// Set the video playback volume.
    SetVolume(Volume),
    /// Set the image fit mode.
    SetFitMode(FitMode),
    /// Set the item transition kind.
    SetTransition(TransitionKind),
    /// Change effect parameters at runtime; applies to the effect
    /// items of the named playlist and updates a running effect
    /// immediately.
    SetEffectParams {
        /// The playlist whose effect items are re-parameterized.
        playlist: PlaylistId,
        /// The new parameter object.
        params: EffectParams,
    },
    /// Create or replace a playlist (runtime state; validated -
    /// persist via `SaveConfig`).
    UpsertPlaylist(Playlist),
    /// Remove a playlist - rejected while a scene or rotation
    /// references it.
    RemovePlaylist(PlaylistId),
    /// Create or replace a scene (validated - referenced
    /// playlists/rotations must exist). Upserting the active scene
    /// re-applies it.
    UpsertScene(Scene),
    /// Remove a scene - the active scene cannot be removed.
    RemoveScene(SceneId),
    /// Persist the configuration to disk (atomic: tmp + rename).
    SaveConfig,
    /// Reload the configuration from disk.
    Reload,
    /// Periodic engine tick (item duration, rotation countdown).
    /// Engine-internal - injected by the runtime clock.
    Tick,
}
