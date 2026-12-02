//! # wallpaper-engine-engine
//!
//! Headless state machine of the `wallpaper-engine` daemon.
//!
//! [`Engine::apply`] is the single mutation point: every
//! [`WallpaperCommand`] - GUI gesture, interface mutation, config
//! edit or clock tick - goes in, and the applied [`DomainEvent`]s
//! come out. Rejections are [`EngineError`]s and emit no event.
//!
//! The engine is fully deterministic: time is injected (`Instant`
//! parameters on `apply`/`tick`/`item_ended`) and shuffle order is
//! seeded (`Engine::new`), so tests reproduce exact event sequences.
//! There is no async and no I/O beyond configuration files.

mod advance_outcome;
mod config;
mod error;
mod playback_controller;
mod playlist_manager;
mod rotation_scheduler;
mod scene_manager;

pub use config::CONFIG_FILE_NAME;
pub use config::Config;
pub use config::ConfigFile;
pub use config::InteractionConfig;
pub use error::EngineError;

use crate::advance_outcome::AdvanceOutcome;
use crate::playback_controller::PlaybackController;
use crate::playlist_manager::PlaylistManager;
use crate::rotation_scheduler::RotationScheduler;
use crate::scene_manager::SceneManager;
use smearor_commons_layer::LayerConfig;
use std::collections::BTreeMap;
use std::collections::HashSet;
use std::path::Path;
use std::path::PathBuf;
use std::time::Instant;
use tracing::debug;
use tracing::warn;
use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_model::FitMode;
use wallpaper_engine_model::LifecycleState;
use wallpaper_engine_model::PlaybackState;
use wallpaper_engine_model::Playlist;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::PlaylistItem;
use wallpaper_engine_model::PlaylistRotation;
use wallpaper_engine_model::RotationName;
use wallpaper_engine_model::Scene;
use wallpaper_engine_model::SceneContent;
use wallpaper_engine_model::SceneId;
use wallpaper_engine_model::SceneOrientation;
use wallpaper_engine_model::Transition;
use wallpaper_engine_model::TransitionKind;
use wallpaper_engine_model::Volume;
use wallpaper_engine_model::WallpaperCommand;
use wallpaper_engine_model::WallpaperId;
use wallpaper_engine_model::WallpaperSnapshot;

/// What the engine currently plays: the scene's content, or a manual
/// override from `SetPlaylist`/`SetRotation`.
#[derive(Debug, Clone)]
enum ActiveContent {
    /// A fixed playlist.
    Playlist(PlaylistId),
    /// A named playlist rotation.
    Rotation(RotationName),
    /// Nothing playable (degenerate config without a usable scene).
    None,
}

/// The wallpaper engine state machine.
///
/// Owns the playlist/scene/rotation registries, the playback cursor
/// and the lifecycle. See the module docs for the apply contract.
pub struct Engine {
    /// Where the config was loaded from; `SaveConfig`/`Reload` target.
    config_path: Option<PathBuf>,
    /// Global `[layer]` defaults.
    layer: LayerConfig,
    /// `[interaction]` adapter settings.
    interaction: InteractionConfig,
    /// Playlist registry.
    playlists: PlaylistManager,
    /// Scene registry plus active scene.
    scenes: SceneManager,
    /// Rotation registry.
    rotations: BTreeMap<RotationName, PlaylistRotation>,
    /// Active content (scene content or manual override).
    content: ActiveContent,
    /// Rotation countdown state.
    scheduler: RotationScheduler,
    /// Item cursor and item-level timing.
    playback: PlaybackController,
    /// Playback state of the active item.
    playback_state: PlaybackState,
    /// Engine lifecycle.
    lifecycle: LifecycleState,
    /// Current content orientation.
    orientation: SceneOrientation,
    /// Current item transition.
    transition: Transition,
    /// Layer overrides of the active scene.
    scene_layer: LayerConfig,
    /// Image fit mode.
    fit_mode: FitMode,
    /// Video volume.
    volume: Volume,
    /// Surface visibility.
    visible: bool,
}

impl Engine {
    /// Builds an engine from a validated [`Config`], activating
    /// `config.active_scene`. `seed` fixes shuffle order; `now`
    /// seeds the item clock.
    pub fn new(config: Config, seed: u64, now: Instant) -> Self {
        let mut engine = Self {
            config_path: config.source_path,
            layer: config.layer,
            interaction: config.interaction,
            playlists: PlaylistManager::new(config.playlists),
            scenes: SceneManager::new(config.scenes, config.active_scene),
            rotations: config.rotations.into_iter().map(|rotation| (rotation.name.clone(), rotation)).collect(),
            content: ActiveContent::None,
            scheduler: RotationScheduler::default(),
            playback: PlaybackController::new(seed, now),
            playback_state: PlaybackState::Playing,
            lifecycle: LifecycleState::Running,
            orientation: SceneOrientation::default(),
            transition: Transition::default(),
            scene_layer: LayerConfig::default(),
            fit_mode: FitMode::default(),
            volume: Volume::default(),
            visible: true,
        };
        engine.activate_active_scene(now);
        engine
    }

    /// Loads `path` and builds an engine from it.
    pub fn load(path: impl AsRef<Path>, seed: u64, now: Instant) -> Result<Self, EngineError> {
        Config::load(path).map(|config| Self::new(config, seed, now))
    }

    /// Applies a command; returns the emitted events in order.
    ///
    /// Rejected commands (`EngineError`) mutate nothing and emit
    /// nothing.
    pub fn apply(&mut self, command: &WallpaperCommand, now: Instant) -> Result<Vec<DomainEvent>, EngineError> {
        debug!(?command, "apply");
        match command {
            WallpaperCommand::Play => Ok(self.cmd_play(now)),
            WallpaperCommand::Pause => Ok(self.cmd_pause()),
            WallpaperCommand::Stop => Ok(self.cmd_stop(now)),
            WallpaperCommand::Next => Ok(self.cmd_next()),
            WallpaperCommand::Previous => Ok(self.cmd_previous()),
            WallpaperCommand::Select(id) => self.cmd_select(id),
            WallpaperCommand::SetScene(id) => self.cmd_set_scene(id, now),
            WallpaperCommand::SetPlaylist(id) => self.cmd_set_playlist(id, now),
            WallpaperCommand::SetRotation { name, enabled } => self.cmd_set_rotation(name, *enabled, now),
            WallpaperCommand::SetOrientation(orientation) => Ok(self.cmd_set_orientation(*orientation)),
            WallpaperCommand::SetVisible(visible) => Ok(self.cmd_set_visible(*visible)),
            WallpaperCommand::Suspend => Ok(self.cmd_suspend()),
            WallpaperCommand::Resume => Ok(self.cmd_resume(now)),
            WallpaperCommand::SetVolume(volume) => Ok(self.cmd_set_volume(*volume)),
            WallpaperCommand::SetFitMode(fit) => Ok(self.cmd_set_fit_mode(*fit)),
            WallpaperCommand::SetTransition(kind) => Ok(self.cmd_set_transition(*kind)),
            WallpaperCommand::SetEffectParams { playlist, params } => self.cmd_set_effect_params(playlist, params.clone()),
            WallpaperCommand::UpsertPlaylist(playlist) => self.cmd_upsert_playlist(playlist.clone(), now),
            WallpaperCommand::RemovePlaylist(id) => self.cmd_remove_playlist(id),
            WallpaperCommand::UpsertScene(scene) => self.cmd_upsert_scene(scene.clone(), now),
            WallpaperCommand::RemoveScene(id) => self.cmd_remove_scene(id),
            WallpaperCommand::SaveConfig => self.cmd_save_config(),
            WallpaperCommand::Reload => self.cmd_reload(now),
            WallpaperCommand::Tick => Ok(self.apply_tick(now)),
        }
    }

    /// Convenience for `apply(Tick, now)` - infallible.
    pub fn tick(&mut self, now: Instant) -> Vec<DomainEvent> {
        self.apply_tick(now)
    }

    /// Renderer end signal (`MediaStream::ended`, video EOS):
    /// advances like a reached item duration, honouring `loop` items
    /// and `RepeatMode`.
    pub fn item_ended(&mut self, now: Instant) -> Vec<DomainEvent> {
        if self.lifecycle == LifecycleState::Suspended || self.playback_state != PlaybackState::Playing {
            self.playback.mark_tick(now);
            return Vec::new();
        }
        self.playback.mark_tick(now);
        let outcome = self
            .active_playlist_id()
            .and_then(|id| self.playlists.get(&id).map(|playlist| self.playback.natural_advance(playlist)));
        let Some(outcome) = outcome else { return Vec::new() };
        self.apply_outcome(outcome)
    }

    /// The next `Instant` a `Tick` becomes due: earliest of the
    /// current item's duration end and the rotation countdown.
    /// `None` while suspended or when nothing is time-driven - the
    /// runtime arms a deadline exactly then.
    pub fn next_due(&self, now: Instant) -> Option<Instant> {
        if self.lifecycle == LifecycleState::Suspended {
            return None;
        }
        let mut due: Option<Instant> = None;
        if self.playback_state == PlaybackState::Playing
            && let Some(remaining) = self.item_remaining()
        {
            due = Some(self.playback.last_tick() + remaining);
        }
        if let ActiveContent::Rotation(name) = &self.content
            && let Some(rotation) = self.rotations.get(name)
            && let Some(remaining) = self.scheduler.remaining(rotation)
        {
            let rotation_due = now + remaining;
            due = Some(due.map_or(rotation_due, |item_due| item_due.min(rotation_due)));
        }
        due
    }

    /// The consistent readable state (§7.4 of the concept).
    pub fn snapshot(&self) -> WallpaperSnapshot {
        WallpaperSnapshot {
            active_scene: self.scenes.active_id().clone(),
            active_playlist: self.active_playlist_id(),
            current_wallpaper: self.current_item_id(),
            current_item: self.active_playlist().and_then(|playlist| self.playback.current(playlist)).cloned(),
            next_item: self.next_item(),
            playback: self.playback_state,
            orientation: self.orientation,
            transition: self.transition,
            fit_mode: self.fit_mode,
            volume: self.volume,
            visible: self.visible,
            lifecycle: self.lifecycle,
            layer: self.effective_layer(),
            playlists: self.playlists.all().cloned().collect(),
            rotations: self.rotations.values().cloned().collect(),
            scenes: self.scenes.all().cloned().collect(),
        }
    }

    /// The layer config for the renderer: global `[layer]` merged
    /// with the active scene's overrides.
    pub fn effective_layer(&self) -> LayerConfig {
        self.layer.clone().merge(&self.scene_layer)
    }

    /// All playlists (listing for interfaces/config GUI).
    pub fn playlists(&self) -> impl Iterator<Item = &Playlist> {
        self.playlists.all()
    }

    /// All scenes.
    pub fn scenes(&self) -> impl Iterator<Item = &Scene> {
        self.scenes.all()
    }

    /// All rotations.
    pub fn rotations(&self) -> impl Iterator<Item = &PlaylistRotation> {
        self.rotations.values()
    }

    /// The interaction adapter configuration (Phase 6).
    pub fn interaction(&self) -> &InteractionConfig {
        &self.interaction
    }

    fn cmd_play(&mut self, now: Instant) -> Vec<DomainEvent> {
        match self.playback_state {
            PlaybackState::Playing => Vec::new(),
            _ => {
                self.playback_state = PlaybackState::Playing;
                self.playback.mark_resumed(now);
                vec![DomainEvent::PlaybackChanged { state: PlaybackState::Playing }]
            }
        }
    }

    fn cmd_pause(&mut self) -> Vec<DomainEvent> {
        if self.playback_state != PlaybackState::Playing {
            return Vec::new();
        }
        self.playback_state = PlaybackState::Paused;
        vec![DomainEvent::PlaybackChanged { state: PlaybackState::Paused }]
    }

    fn cmd_stop(&mut self, now: Instant) -> Vec<DomainEvent> {
        let mut events = Vec::new();
        self.playback_state = PlaybackState::Stopped;
        events.push(DomainEvent::PlaybackChanged { state: PlaybackState::Stopped });
        if let Some(id) = self.active_playlist_id()
            && let Some(playlist) = self.playlists.get(&id)
        {
            self.playback.load(playlist, now);
        }
        if let Some(id) = self.current_item_id() {
            events.push(DomainEvent::WallpaperChanged { wallpaper: id });
        }
        events
    }

    fn cmd_next(&mut self) -> Vec<DomainEvent> {
        if self.active_playlist_id().is_none() || self.playback.next().is_none() {
            return Vec::new();
        }
        self.emit_wallpaper_changed()
    }

    fn cmd_previous(&mut self) -> Vec<DomainEvent> {
        if self.active_playlist().is_none() || self.playback.previous().is_none() {
            return Vec::new();
        }
        self.emit_wallpaper_changed()
    }

    fn cmd_select(&mut self, id: &WallpaperId) -> Result<Vec<DomainEvent>, EngineError> {
        let playlist = self.active_playlist().cloned().ok_or_else(|| EngineError::WallpaperNotFound(id.clone()))?;
        let Some(index) = playlist.items.iter().position(|item| &item.id == id) else {
            return Err(EngineError::WallpaperNotFound(id.clone()));
        };
        self.playback.select(index);
        Ok(self.emit_wallpaper_changed())
    }

    fn cmd_set_scene(&mut self, id: &SceneId, now: Instant) -> Result<Vec<DomainEvent>, EngineError> {
        if self.scenes.get(id).is_none() {
            return Err(EngineError::SceneNotFound(id.clone()));
        }
        let changed = self.scenes.active_id() != id;
        self.scenes.set_active(id.clone());
        let mut events = Vec::new();
        if changed {
            events.push(DomainEvent::SceneChanged { scene: id.clone() });
        }
        events.extend(self.activate_active_scene(now));
        Ok(events)
    }

    fn cmd_set_playlist(&mut self, id: &PlaylistId, now: Instant) -> Result<Vec<DomainEvent>, EngineError> {
        if !self.playlists.contains(id) {
            return Err(EngineError::PlaylistNotFound(id.clone()));
        }
        self.content = ActiveContent::Playlist(id.clone());
        self.scheduler.stop();
        Ok(self.activate_playlist(id.clone(), false, now))
    }

    fn cmd_set_rotation(&mut self, name: &RotationName, enabled: bool, now: Instant) -> Result<Vec<DomainEvent>, EngineError> {
        if !self.rotations.contains_key(name) {
            return Err(EngineError::RotationNotFound(name.clone()));
        }
        if !enabled {
            // Freeze on the currently playing playlist.
            if let Some(playlist) = self.active_playlist_id() {
                self.content = ActiveContent::Playlist(playlist);
            }
            self.scheduler.stop();
            return Ok(Vec::new());
        }
        self.content = ActiveContent::Rotation(name.clone());
        self.scheduler.start(name.clone());
        let Some(first) = self.rotations.get(name).and_then(|rotation| rotation.playlist_at(0)).cloned() else {
            return Ok(Vec::new());
        };
        Ok(self.activate_playlist(first, true, now))
    }

    fn cmd_set_orientation(&mut self, orientation: SceneOrientation) -> Vec<DomainEvent> {
        if self.orientation == orientation {
            return Vec::new();
        }
        self.orientation = orientation;
        vec![DomainEvent::OrientationChanged { orientation }]
    }

    fn cmd_set_visible(&mut self, visible: bool) -> Vec<DomainEvent> {
        if self.visible == visible {
            return Vec::new();
        }
        self.visible = visible;
        vec![DomainEvent::VisibilityChanged { visible }]
    }

    fn cmd_suspend(&mut self) -> Vec<DomainEvent> {
        if self.lifecycle == LifecycleState::Suspended {
            return Vec::new();
        }
        self.lifecycle = LifecycleState::Suspended;
        vec![DomainEvent::LifecycleChanged {
            state: LifecycleState::Suspended,
        }]
    }

    fn cmd_resume(&mut self, now: Instant) -> Vec<DomainEvent> {
        if self.lifecycle == LifecycleState::Running {
            return Vec::new();
        }
        self.lifecycle = LifecycleState::Running;
        self.playback.mark_resumed(now);
        vec![DomainEvent::LifecycleChanged {
            state: LifecycleState::Running,
        }]
    }

    fn cmd_set_volume(&mut self, volume: Volume) -> Vec<DomainEvent> {
        if self.volume == volume {
            return Vec::new();
        }
        self.volume = volume;
        vec![DomainEvent::VolumeChanged { volume }]
    }

    fn cmd_set_fit_mode(&mut self, fit_mode: FitMode) -> Vec<DomainEvent> {
        if self.fit_mode == fit_mode {
            return Vec::new();
        }
        self.fit_mode = fit_mode;
        vec![DomainEvent::FitModeChanged { fit: fit_mode }]
    }

    fn cmd_set_transition(&mut self, kind: TransitionKind) -> Vec<DomainEvent> {
        if self.transition.kind == kind {
            return Vec::new();
        }
        self.transition.kind = kind;
        vec![DomainEvent::TransitionChanged { transition: kind }]
    }

    fn cmd_set_effect_params(&mut self, playlist: &PlaylistId, params: wallpaper_engine_model::EffectParams) -> Result<Vec<DomainEvent>, EngineError> {
        let Some(playlist) = self.playlists.get_mut(playlist) else {
            return Err(EngineError::PlaylistNotFound(playlist.clone()));
        };
        for item in &mut playlist.items {
            if let wallpaper_engine_model::WallpaperSource::Effect { params: item_params, .. } = &mut item.source {
                *item_params = params.clone();
            }
        }
        Ok(vec![DomainEvent::EffectParamsChanged { playlist: playlist.id.clone() }])
    }

    fn cmd_upsert_playlist(&mut self, playlist: Playlist, now: Instant) -> Result<Vec<DomainEvent>, EngineError> {
        validate_playlist(&playlist)?;
        let is_active = self.active_playlist_id().as_ref() == Some(&playlist.id);
        let id = playlist.id.clone();
        self.playlists.upsert(playlist.clone());
        let mut events = vec![DomainEvent::PlaylistDefined { playlist: id }];
        if is_active {
            self.playback.load(&playlist, now);
            events.extend(self.emit_wallpaper_changed());
        }
        Ok(events)
    }

    fn cmd_remove_playlist(&mut self, id: &PlaylistId) -> Result<Vec<DomainEvent>, EngineError> {
        if !self.playlists.contains(id) {
            return Err(EngineError::PlaylistNotFound(id.clone()));
        }
        let referenced = self.scenes.all().any(|scene| scene.content == SceneContent::Playlist(id.clone()))
            || self
                .rotations
                .values()
                .any(|rotation| rotation.entries.iter().any(|entry| &entry.playlist == id))
            || self.active_playlist_id().as_ref() == Some(id);
        if referenced {
            return Err(EngineError::PlaylistInUse(id.clone()));
        }
        self.playlists.remove(id);
        Ok(vec![DomainEvent::PlaylistRemoved { playlist: id.clone() }])
    }

    fn cmd_upsert_scene(&mut self, scene: Scene, now: Instant) -> Result<Vec<DomainEvent>, EngineError> {
        self.validate_scene(&scene)?;
        let id = scene.id.clone();
        let is_active = self.scenes.active_id() == &id;
        self.scenes.upsert(scene);
        let mut events = vec![DomainEvent::SceneDefined { scene: id }];
        if is_active {
            events.extend(self.activate_active_scene(now));
        }
        Ok(events)
    }

    fn cmd_remove_scene(&mut self, id: &SceneId) -> Result<Vec<DomainEvent>, EngineError> {
        if self.scenes.active_id() == id {
            return Err(EngineError::SceneIsActive(id.clone()));
        }
        if self.scenes.get(id).is_none() {
            return Err(EngineError::SceneNotFound(id.clone()));
        }
        self.scenes.remove(id);
        Ok(vec![DomainEvent::SceneRemoved { scene: id.clone() }])
    }

    fn cmd_save_config(&mut self) -> Result<Vec<DomainEvent>, EngineError> {
        let path = self.config_path.clone().ok_or(EngineError::NoConfigPath)?;
        let mut config = self.to_config();
        config.save(path)?;
        Ok(vec![DomainEvent::ConfigSaved])
    }

    fn cmd_reload(&mut self, now: Instant) -> Result<Vec<DomainEvent>, EngineError> {
        let path = self.config_path.clone().ok_or(EngineError::NoConfigPath)?;
        let config = Config::load(&path)?;
        let active = if config.scenes.iter().any(|scene| &scene.id == self.scenes.active_id()) {
            self.scenes.active_id().clone()
        } else {
            config.active_scene.clone()
        };
        self.config_path = config.source_path;
        self.layer = config.layer;
        self.interaction = config.interaction;
        self.playlists = PlaylistManager::new(config.playlists);
        self.rotations = config.rotations.into_iter().map(|rotation| (rotation.name.clone(), rotation)).collect();
        let scene_changed = self.scenes.active_id() != &active;
        self.scenes = SceneManager::new(config.scenes, active.clone());
        let mut events = Vec::new();
        if scene_changed {
            events.push(DomainEvent::SceneChanged { scene: active });
        }
        events.extend(self.activate_active_scene(now));
        events.push(DomainEvent::ConfigReloaded);
        Ok(events)
    }

    /// Tick handler: rotation countdown (wall-clock) first, then
    /// item auto-advance while `Playing`.
    fn apply_tick(&mut self, now: Instant) -> Vec<DomainEvent> {
        if self.lifecycle == LifecycleState::Suspended {
            self.playback.mark_tick(now);
            return Vec::new();
        }
        let dt = now.saturating_duration_since(self.playback.last_tick());
        self.playback.mark_tick(now);
        let mut events = Vec::new();
        // The rotation countdown runs on wall time; a switch fully
        // supersedes the item advance this tick - the fresh playlist's
        // first item must not inherit the accumulated `dt`.
        let mut playlist_switched = false;
        if let ActiveContent::Rotation(name) = &self.content {
            let name = name.clone();
            // The scheduler entry advances before the playlist switch -
            // capture the pre-switch state now so change events diff
            // against the playlist that is still playing.
            let previous_playlist = self.active_playlist_id();
            let previous_item = self.current_item_id();
            if let Some(rotation) = self.rotations.get(&name)
                && let Some(next) = self.scheduler.tick(dt, rotation)
            {
                events.extend(self.activate_playlist_inner(next, true, now, previous_playlist, previous_item));
                playlist_switched = true;
            }
        }
        if playlist_switched || self.playback_state != PlaybackState::Playing {
            return events;
        }
        self.playback.tick(dt);
        if !self.item_remaining().is_some_and(|remaining| remaining.is_zero()) {
            return events;
        }
        if let Some(outcome) = self
            .active_playlist_id()
            .and_then(|id| self.playlists.get(&id).map(|playlist| self.playback.natural_advance(playlist)))
        {
            events.extend(self.apply_outcome(outcome));
        }
        events
    }

    /// Applies an `AdvanceOutcome`: replay silently, item switch, or
    /// end-of-playlist stop.
    fn apply_outcome(&mut self, outcome: AdvanceOutcome) -> Vec<DomainEvent> {
        match outcome {
            AdvanceOutcome::Stay => Vec::new(),
            AdvanceOutcome::Item(_) => self.emit_wallpaper_changed(),
            AdvanceOutcome::End => {
                self.playback_state = PlaybackState::Stopped;
                vec![DomainEvent::PlaybackChanged { state: PlaybackState::Stopped }]
            }
        }
    }

    /// Remaining display time of the current item, if it has an
    /// effective duration.
    fn item_remaining(&self) -> Option<std::time::Duration> {
        let playlist = self.active_playlist()?;
        let item = self.playback.current(playlist)?;
        let duration = item.effective_duration(playlist.default_duration)?;
        Some(duration.as_duration().saturating_sub(self.playback.elapsed()))
    }

    /// Emits `WallpaperChanged` for the current item, if any.
    fn emit_wallpaper_changed(&self) -> Vec<DomainEvent> {
        self.current_item_id()
            .map(|id| vec![DomainEvent::WallpaperChanged { wallpaper: id }])
            .unwrap_or_default()
    }

    /// The current item's id in the active playlist.
    fn current_item_id(&self) -> Option<WallpaperId> {
        self.active_playlist()
            .and_then(|playlist| self.playback.current(playlist))
            .map(|item| item.id.clone())
    }

    /// The item the next natural advance lands on (snapshot prefetch
    /// hint).
    fn next_item(&self) -> Option<PlaylistItem> {
        let playlist = self.active_playlist()?;
        self.playback.peek_next(playlist).and_then(|index| playlist.items.get(index)).cloned()
    }

    /// The playlist id currently being played.
    fn active_playlist_id(&self) -> Option<PlaylistId> {
        match &self.content {
            ActiveContent::Playlist(id) => Some(id.clone()),
            ActiveContent::Rotation(name) => self
                .rotations
                .get(name)
                .and_then(|rotation| rotation.entries.get(self.scheduler.entry_index() % rotation.entries.len().max(1)))
                .map(|entry| entry.playlist.clone()),
            ActiveContent::None => None,
        }
    }

    /// The playlist currently being played.
    fn active_playlist(&self) -> Option<&Playlist> {
        self.active_playlist_id().and_then(|id| self.playlists.get(&id))
    }

    /// Loads `playlist` into the cursor and emits the resulting
    /// playlist/wallpaper change events. Reapplies `Playing` if the
    /// engine had stopped.
    fn activate_playlist(&mut self, id: PlaylistId, via_rotation: bool, now: Instant) -> Vec<DomainEvent> {
        let previous_playlist = self.active_playlist_id();
        let previous_item = self.current_item_id();
        self.activate_playlist_inner(id, via_rotation, now, previous_playlist, previous_item)
    }

    /// `activate_playlist` with an explicit pre-switch state - the
    /// rotation scheduler advances its entry before the playlist
    /// switch, so the tick path passes the state it captured first.
    fn activate_playlist_inner(
        &mut self,
        id: PlaylistId,
        via_rotation: bool,
        now: Instant,
        previous_playlist: Option<PlaylistId>,
        previous_item: Option<WallpaperId>,
    ) -> Vec<DomainEvent> {
        let Some(playlist) = self.playlists.get(&id).cloned() else {
            warn!(%id, "activating unknown playlist");
            return Vec::new();
        };
        self.playback.load(&playlist, now);
        let mut events = Vec::new();
        if previous_playlist.as_ref() != Some(&id) {
            events.push(DomainEvent::PlaylistChanged { playlist: id, via_rotation });
        }
        if self.current_item_id() != previous_item {
            events.extend(self.emit_wallpaper_changed());
        }
        if self.playback_state == PlaybackState::Stopped {
            self.playback_state = PlaybackState::Playing;
            events.push(DomainEvent::PlaybackChanged { state: PlaybackState::Playing });
        }
        events
    }

    /// Applies the active scene's fields and content.
    fn activate_active_scene(&mut self, now: Instant) -> Vec<DomainEvent> {
        let Some(scene) = self.scenes.active().cloned() else {
            self.content = ActiveContent::None;
            return Vec::new();
        };
        let mut events = Vec::new();
        if scene.orientation != self.orientation {
            self.orientation = scene.orientation;
            events.push(DomainEvent::OrientationChanged {
                orientation: scene.orientation,
            });
        }
        if scene.transition != self.transition {
            self.transition = scene.transition;
            events.push(DomainEvent::TransitionChanged {
                transition: scene.transition.kind,
            });
        }
        self.scene_layer = scene.layer;
        match scene.content {
            SceneContent::Playlist(id) => {
                self.content = ActiveContent::Playlist(id.clone());
                self.scheduler.stop();
                events.extend(self.activate_playlist(id, false, now));
            }
            SceneContent::Rotation(name) => {
                self.content = ActiveContent::Rotation(name.clone());
                self.scheduler.start(name.clone());
                if let Some(first) = self.rotations.get(&name).and_then(|rotation| rotation.playlist_at(0)).cloned() {
                    events.extend(self.activate_playlist(first, true, now));
                }
            }
        }
        events
    }

    /// Validates a scene's references against the registries.
    fn validate_scene(&self, scene: &Scene) -> Result<(), EngineError> {
        match &scene.content {
            SceneContent::Playlist(id) if !self.playlists.contains(id) => Err(EngineError::PlaylistNotFound(id.clone())),
            SceneContent::Rotation(name) if !self.rotations.contains_key(name) => Err(EngineError::RotationNotFound(name.clone())),
            _ => Ok(()),
        }
    }

    /// Collects the runtime state back into a [`Config`].
    fn to_config(&self) -> Config {
        Config {
            source_path: self.config_path.clone(),
            active_scene: self.scenes.active_id().clone(),
            layer: self.layer.clone(),
            interaction: self.interaction.clone(),
            playlists: self.playlists.all().cloned().collect(),
            rotations: self.rotations.values().cloned().collect(),
            scenes: self.scenes.all().cloned().collect(),
        }
    }
}

/// Validates a playlist for `UpsertPlaylist`: non-empty, unique item
/// ids, sources compatible with `kind`.
fn validate_playlist(playlist: &Playlist) -> Result<(), EngineError> {
    if playlist.items.is_empty() {
        return Err(EngineError::EmptyPlaylist(playlist.name.to_string()));
    }
    let mut ids = HashSet::with_capacity(playlist.items.len());
    for (index, item) in playlist.items.iter().enumerate() {
        if !ids.insert(item.id.as_str()) {
            return Err(EngineError::DuplicateItemId {
                playlist: playlist.name.to_string(),
                id: item.id.to_string(),
            });
        }
        if !item.source.fits_playlist(playlist.kind) {
            return Err(EngineError::IncompatibleItem {
                playlist: playlist.name.to_string(),
                index,
                kind: format!("{:?}", playlist.kind).to_lowercase(),
            });
        }
    }
    Ok(())
}
