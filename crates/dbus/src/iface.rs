//! The `io.smearor.WallPaperEngine1` interface impl - zbus wants
//! the whole interface in one `#[interface]` block, so this file
//! holds the method signatures (thin `send_confirmed` adapters),
//! the read properties and the signal declarations.

use crate::error::failed;
use crate::error::invalid_args;
use crate::service::WallpaperService;
use crate::wire;
use std::collections::HashMap;
use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_model::EffectParams;
use wallpaper_engine_model::FitMode;
use wallpaper_engine_model::LifecycleState;
use wallpaper_engine_model::Playlist;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::RotationName;
use wallpaper_engine_model::Scene;
use wallpaper_engine_model::SceneId;
use wallpaper_engine_model::TransitionKind;
use wallpaper_engine_model::Volume;
use wallpaper_engine_model::WallpaperCommand;
use wallpaper_engine_model::WallpaperId;
use zbus::fdo;
use zbus::interface;
use zbus::object_server::SignalEmitter;
use zvariant::Value;

/// Dispatches a command confirmed against its first emitted event;
/// `matches` accepts the confirming `DomainEvent` kind.
async fn dispatch(service: &WallpaperService, command: WallpaperCommand, matches: impl Fn(&DomainEvent) -> bool) -> fdo::Result<()> {
    service.handle.send_confirmed(command, matches).await.map(|_| ()).map_err(failed)
}

#[allow(clippy::too_many_arguments)]
#[interface(name = "io.smearor.WallPaperEngine1")]
impl WallpaperService {
    /// `Play()` - resume playback.
    async fn play(&self) -> fdo::Result<()> {
        dispatch(self, WallpaperCommand::Play, |event| matches!(event, DomainEvent::PlaybackChanged { .. })).await
    }

    /// `Pause()` - pause playback.
    async fn pause(&self) -> fdo::Result<()> {
        dispatch(self, WallpaperCommand::Pause, |event| matches!(event, DomainEvent::PlaybackChanged { .. })).await
    }

    /// `Stop()` - stop playback.
    async fn stop(&self) -> fdo::Result<()> {
        dispatch(self, WallpaperCommand::Stop, |event| matches!(event, DomainEvent::PlaybackChanged { .. })).await
    }

    /// `Next()` - advance to the next item.
    async fn next(&self) -> fdo::Result<()> {
        dispatch(self, WallpaperCommand::Next, |event| matches!(event, DomainEvent::WallpaperChanged { .. })).await
    }

    /// `Previous()` - go back to the previous item.
    async fn previous(&self) -> fdo::Result<()> {
        dispatch(self, WallpaperCommand::Previous, |event| matches!(event, DomainEvent::WallpaperChanged { .. })).await
    }

    /// `Select(s)` - jump to the item `id` (rejects unknown ids).
    async fn select(&self, id: &str) -> fdo::Result<()> {
        let id = WallpaperId::from(id);
        let known = self
            .handle
            .snapshot()
            .playlists
            .iter()
            .flat_map(|playlist| playlist.items.iter())
            .any(|item| item.id == id);
        if !known {
            return Err(invalid_args(format!("unknown wallpaper item: {id}")));
        }
        dispatch(self, WallpaperCommand::Select(id), |event| matches!(event, DomainEvent::WallpaperChanged { .. })).await
    }

    /// `SetScene(s)` - switch the active scene.
    async fn set_scene(&self, id: &str) -> fdo::Result<()> {
        let id = SceneId::new(id);
        if !self.handle.snapshot().scenes.iter().any(|scene| scene.id == id) {
            return Err(invalid_args(format!("unknown scene: {id}")));
        }
        dispatch(self, WallpaperCommand::SetScene(id), |event| matches!(event, DomainEvent::SceneChanged { .. })).await
    }

    /// `SetPlaylist(s)` - switch the active playlist.
    async fn set_playlist(&self, id: &str) -> fdo::Result<()> {
        let id = PlaylistId::new(id);
        if !self.handle.snapshot().playlists.iter().any(|playlist| playlist.id == id) {
            return Err(invalid_args(format!("unknown playlist: {id}")));
        }
        dispatch(self, WallpaperCommand::SetPlaylist(id), |event| matches!(event, DomainEvent::PlaylistChanged { .. })).await
    }

    /// `SetRotation(s, b)` - start/stop a named playlist rotation.
    async fn set_rotation(&self, name: &str, enabled: bool) -> fdo::Result<()> {
        let name = RotationName::new(name);
        if !self.handle.snapshot().rotations.iter().any(|rotation| rotation.name == name) {
            return Err(invalid_args(format!("unknown rotation: {name}")));
        }
        dispatch(self, WallpaperCommand::SetRotation { name, enabled }, |event| {
            matches!(event, DomainEvent::PlaylistChanged { .. })
        })
        .await
    }

    /// `SetOrientation(s, d)` - `anchor` empty: absolute `value`
    /// degrees; else seat assignment (`value` = perimeter offset,
    /// `NaN` = unpinned).
    async fn set_orientation(&self, anchor: &str, value: f64) -> fdo::Result<()> {
        let orientation = wire::orientation_from_tuple(anchor, value)?;
        dispatch(self, WallpaperCommand::SetOrientation(orientation), |event| {
            matches!(event, DomainEvent::OrientationChanged { .. })
        })
        .await
    }

    /// `SetVisible(b)` - show or hide the surface.
    async fn set_visible(&self, visible: bool) -> fdo::Result<()> {
        dispatch(self, WallpaperCommand::SetVisible(visible), |event| matches!(event, DomainEvent::VisibilityChanged { .. })).await
    }

    /// `Suspend()` - tear down surfaces, freeze the clock.
    async fn suspend(&self) -> fdo::Result<()> {
        dispatch(self, WallpaperCommand::Suspend, |event| {
            matches!(
                event,
                DomainEvent::LifecycleChanged {
                    state: LifecycleState::Suspended
                }
            )
        })
        .await
    }

    /// `Resume()` - rebuild surfaces after a suspend.
    async fn resume(&self) -> fdo::Result<()> {
        dispatch(self, WallpaperCommand::Resume, |event| {
            matches!(
                event,
                DomainEvent::LifecycleChanged {
                    state: LifecycleState::Running
                }
            )
        })
        .await
    }

    /// `SetVolume(d)` - video volume, clamped to `0.0..=1.0`.
    async fn set_volume(&self, volume: f64) -> fdo::Result<()> {
        dispatch(self, WallpaperCommand::SetVolume(Volume::new(volume as f32)), |event| {
            matches!(event, DomainEvent::VolumeChanged { .. })
        })
        .await
    }

    /// `SetFitMode(s)` - image fit mode (`fill`/`fit`/`stretch`/`tile`).
    async fn set_fit_mode(&self, fit: &str) -> fdo::Result<()> {
        let fit = wire::parse_name::<FitMode>(fit, "fit mode")?;
        dispatch(self, WallpaperCommand::SetFitMode(fit), |event| matches!(event, DomainEvent::FitModeChanged { .. })).await
    }

    /// `SetTransition(s)` - item transition kind
    /// (`crossfade`/`fade`/`slide`/`rotate`/`zoom`).
    async fn set_transition(&self, kind: &str) -> fdo::Result<()> {
        let kind = wire::parse_name::<TransitionKind>(kind, "transition kind")?;
        dispatch(self, WallpaperCommand::SetTransition(kind), |event| matches!(event, DomainEvent::TransitionChanged { .. })).await
    }

    /// `SetEffectParams(s, a{sv})` - replace effect parameters of a
    /// playlist's `effect` items.
    async fn set_effect_params(&self, playlist: &str, params: HashMap<String, Value<'_>>) -> fdo::Result<()> {
        let playlist = PlaylistId::new(playlist);
        if !self.handle.snapshot().playlists.iter().any(|entry| entry.id == playlist) {
            return Err(invalid_args(format!("unknown playlist: {playlist}")));
        }
        let params = EffectParams::new(wire::dict_to_json(params)?);
        dispatch(self, WallpaperCommand::SetEffectParams { playlist, params }, |event| {
            matches!(event, DomainEvent::EffectParamsChanged { .. })
        })
        .await
    }

    /// `UpsertPlaylist(a{sv})` - create or update a playlist; the
    /// dict uses the `Playlist` field names.
    async fn upsert_playlist(&self, playlist: HashMap<String, Value<'_>>) -> fdo::Result<()> {
        let playlist: Playlist = serde_json::from_value(wire::dict_to_json(playlist)?).map_err(|error| invalid_args(format!("playlist: {error}")))?;
        dispatch(self, WallpaperCommand::UpsertPlaylist(playlist), |event| matches!(event, DomainEvent::PlaylistDefined { .. })).await
    }

    /// `RemovePlaylist(s)` - remove a playlist by id.
    async fn remove_playlist(&self, id: &str) -> fdo::Result<()> {
        dispatch(self, WallpaperCommand::RemovePlaylist(PlaylistId::new(id)), |event| {
            matches!(event, DomainEvent::PlaylistRemoved { .. })
        })
        .await
    }

    /// `UpsertScene(a{sv})` - create or update a scene; the dict
    /// uses the `Scene` field names.
    async fn upsert_scene(&self, scene: HashMap<String, Value<'_>>) -> fdo::Result<()> {
        let scene: Scene = serde_json::from_value(wire::dict_to_json(scene)?).map_err(|error| invalid_args(format!("scene: {error}")))?;
        dispatch(self, WallpaperCommand::UpsertScene(scene), |event| matches!(event, DomainEvent::SceneDefined { .. })).await
    }

    /// `RemoveScene(s)` - remove a scene by id.
    async fn remove_scene(&self, id: &str) -> fdo::Result<()> {
        dispatch(self, WallpaperCommand::RemoveScene(SceneId::new(id)), |event| {
            matches!(event, DomainEvent::SceneRemoved { .. })
        })
        .await
    }

    /// `SaveConfig()` - persist the configuration to disk.
    async fn save_config(&self) -> fdo::Result<()> {
        dispatch(self, WallpaperCommand::SaveConfig, |event| matches!(event, DomainEvent::ConfigSaved)).await
    }

    /// `Reload()` - reload the configuration from disk.
    async fn reload(&self) -> fdo::Result<()> {
        dispatch(self, WallpaperCommand::Reload, |event| matches!(event, DomainEvent::ConfigReloaded)).await
    }

    /// `ListScenes() -> aa{sv}` - all configured scenes as dicts.
    async fn list_scenes(&self) -> Vec<wire::Dict> {
        self.handle.snapshot().scenes.iter().map(wire::dict_of).collect()
    }

    /// `ListPlaylists() -> aa{sv}` - all configured playlists.
    async fn list_playlists(&self) -> Vec<wire::Dict> {
        self.handle.snapshot().playlists.iter().map(wire::dict_of).collect()
    }

    /// `GetCurrent() -> a{sv}` - the full current snapshot as a dict.
    async fn get_current(&self) -> wire::Dict {
        wire::dict_of(&self.handle.snapshot())
    }

    /// `Visible` property - surface visibility.
    #[zbus(property(emits_changed_signal = "false"))]
    async fn visible(&self) -> bool {
        self.handle.snapshot().visible
    }

    /// `Playback` property - playback state as its lowercase name.
    #[zbus(property(emits_changed_signal = "false"))]
    async fn playback(&self) -> String {
        wire::name_of(&self.handle.snapshot().playback)
    }

    /// `CurrentWallpaper` property - active item id ("" when none).
    #[zbus(property(emits_changed_signal = "false"))]
    async fn current_wallpaper(&self) -> String {
        self.handle.snapshot().current_wallpaper.map(|id| id.to_string()).unwrap_or_default()
    }

    /// `ActiveScene` property - the active scene id.
    #[zbus(property(emits_changed_signal = "false"))]
    async fn active_scene(&self) -> String {
        self.handle.snapshot().active_scene.to_string()
    }

    /// `Lifecycle` property - engine lifecycle as its name.
    #[zbus(property(emits_changed_signal = "false"))]
    async fn lifecycle(&self) -> String {
        wire::name_of(&self.handle.snapshot().lifecycle)
    }

    /// `Volume` property - video volume `0.0..=1.0`.
    #[zbus(property(emits_changed_signal = "false"))]
    async fn volume(&self) -> f64 {
        f64::from(self.handle.snapshot().volume.get())
    }

    /// Emitted when the active wallpaper item changed.
    #[zbus(signal)]
    pub async fn wallpaper_changed(emitter: &SignalEmitter<'_>, wallpaper: String) -> zbus::Result<()>;

    /// Emitted when the active playlist changed (`via_rotation`
    /// marks rotation-driven switches).
    #[zbus(signal)]
    pub async fn playlist_changed(emitter: &SignalEmitter<'_>, playlist: String, via_rotation: bool) -> zbus::Result<()>;

    /// Emitted when the active scene changed.
    #[zbus(signal)]
    pub async fn scene_changed(emitter: &SignalEmitter<'_>, scene: String) -> zbus::Result<()>;

    /// Emitted when the playback state changed.
    #[zbus(signal)]
    pub async fn playback_changed(emitter: &SignalEmitter<'_>, state: &str) -> zbus::Result<()>;

    /// Emitted when the content orientation changed; `(anchor,
    /// value)` like `SetOrientation`.
    #[zbus(signal)]
    pub async fn orientation_changed(emitter: &SignalEmitter<'_>, orientation: (String, f64)) -> zbus::Result<()>;

    /// Emitted when surface visibility toggled.
    #[zbus(signal)]
    pub async fn visibility_changed(emitter: &SignalEmitter<'_>, visible: bool) -> zbus::Result<()>;

    /// Emitted when the lifecycle changed (`running`/`suspended`).
    #[zbus(signal)]
    pub async fn lifecycle_changed(emitter: &SignalEmitter<'_>, state: &str) -> zbus::Result<()>;

    /// Emitted when the volume changed.
    #[zbus(signal)]
    pub async fn volume_changed(emitter: &SignalEmitter<'_>, volume: f64) -> zbus::Result<()>;

    /// Emitted when the image fit mode changed.
    #[zbus(signal)]
    pub async fn fit_mode_changed(emitter: &SignalEmitter<'_>, fit: &str) -> zbus::Result<()>;

    /// Emitted when the transition kind changed.
    #[zbus(signal)]
    pub async fn transition_changed(emitter: &SignalEmitter<'_>, transition: &str) -> zbus::Result<()>;

    /// Emitted when a playlist's effect params changed.
    #[zbus(signal)]
    pub async fn effect_params_changed(emitter: &SignalEmitter<'_>, playlist: String) -> zbus::Result<()>;

    /// Emitted when an interaction was dispatched to the effects.
    #[zbus(signal)]
    pub async fn interaction_dispatched(emitter: &SignalEmitter<'_>, event: &str) -> zbus::Result<()>;

    /// Emitted when a playlist was created or updated.
    #[zbus(signal)]
    pub async fn playlist_defined(emitter: &SignalEmitter<'_>, playlist: String) -> zbus::Result<()>;

    /// Emitted when a playlist was removed.
    #[zbus(signal)]
    pub async fn playlist_removed(emitter: &SignalEmitter<'_>, playlist: String) -> zbus::Result<()>;

    /// Emitted when a scene was created or updated.
    #[zbus(signal)]
    pub async fn scene_defined(emitter: &SignalEmitter<'_>, scene: String) -> zbus::Result<()>;

    /// Emitted when a scene was removed.
    #[zbus(signal)]
    pub async fn scene_removed(emitter: &SignalEmitter<'_>, scene: String) -> zbus::Result<()>;

    /// Emitted when the configuration was persisted.
    #[zbus(signal)]
    pub async fn config_saved(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;

    /// Emitted when the configuration was reloaded.
    #[zbus(signal)]
    pub async fn config_reloaded(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;
}
