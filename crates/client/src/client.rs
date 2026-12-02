//! `WallpaperClient` - the type plus its transport core. Documents
//! are hand-written GraphQL strings whose selections match the
//! `wire` mirror structs field for field (serde_json value mapping -
//! the `serde_json`-mapping option the concept allows; cynic's
//! derived enum serde would collide with the model's lowercase wire
//! format under workspace feature unification).

use futures_util::Stream;
use futures_util::StreamExt;
use serde::de::DeserializeOwned;
use serde_json::Value;
use serde_json::json;
use wallpaper_engine_model::FitMode;
use wallpaper_engine_model::LifecycleState;
use wallpaper_engine_model::PlaybackState;
use wallpaper_engine_model::Playlist;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::PlaylistRotation;
use wallpaper_engine_model::RotationName;
use wallpaper_engine_model::Scene;
use wallpaper_engine_model::SceneId;
use wallpaper_engine_model::SceneOrientation;
use wallpaper_engine_model::TransitionKind;
use wallpaper_engine_model::Volume;
use wallpaper_engine_model::WallpaperId;

use crate::Applied;
use crate::ClientError;
use crate::Endpoint;
use crate::Scene as SceneView;
use crate::Snapshot;
use crate::WallpaperEvent;
use crate::input::OrientationInput;
use crate::input::PlaylistInput;
use crate::input::SceneInput;
use crate::subscription::subscribe;
use crate::wire::AppliedObject;
use crate::wire::EventKind;
use crate::wire::PlaylistObject;
use crate::wire::RotationObject;
use crate::wire::SceneObject;
use crate::wire::Screaming;
use crate::wire::SnapshotObject;

/// Typed client for the daemon's GraphQL endpoint - every schema
/// field behind a method; model types in, model types out.
pub struct WallpaperClient {
    /// HTTP transport for queries and mutations.
    http: reqwest::Client,
    /// `http(s)://host:port/graphql` endpoint URL - subscriptions
    /// derive the `ws(s)://` transport from it.
    endpoint: Endpoint,
}

impl WallpaperClient {
    /// Builds a client for `endpoint` (`http://host:port/graphql` -
    /// `ws(s)://` is derived for subscriptions).
    pub fn new(endpoint: impl Into<Endpoint>) -> Self {
        Self {
            http: reqwest::Client::new(),
            endpoint: endpoint.into(),
        }
    }

    /// POSTs a GraphQL document and decodes `data[field]` through
    /// serde - the shared transport tail for queries and mutations.
    /// `errors` arrays surface as [`ClientError::Graphql`].
    async fn post_and_decode<T: DeserializeOwned>(&self, document: &str, variables: Value, field: &'static str) -> Result<T, ClientError> {
        let response = self
            .http
            .post(self.endpoint.as_str())
            .json(&json!({ "query": document, "variables": variables }))
            .send()
            .await?
            .error_for_status()?;
        let body: Value = response.json().await?;
        if let Some(errors) = body.get("errors") {
            return Err(ClientError::Graphql(errors.clone()));
        }
        let data = body.get("data").filter(|d| !d.is_null());
        let value = data.and_then(|d| d.get(field)).ok_or_else(|| match data {
            None => ClientError::NoData,
            Some(_) => ClientError::FieldNotFound(field.to_string()),
        })?;
        serde_json::from_value(value.clone()).map_err(ClientError::Decode)
    }

    /// Runs a mutation document and decodes the `Applied` payload.
    async fn apply(&self, document: &str, variables: Value, field: &'static str) -> Result<Applied, ClientError> {
        Applied::try_from(self.post_and_decode::<AppliedObject>(document, variables, field).await?)
    }

    // ---- queries ----

    /// The full current engine snapshot (`current`).
    pub async fn current(&self) -> Result<Snapshot, ClientError> {
        Snapshot::try_from(self.post_and_decode::<SnapshotObject>(crate::documents::CURRENT, json!({}), "current").await?)
    }

    /// All configured playlists (`playlists`).
    pub async fn playlists(&self) -> Result<Vec<Playlist>, ClientError> {
        self.post_and_decode::<Vec<PlaylistObject>>(crate::documents::PLAYLISTS, json!({}), "playlists")
            .await?
            .into_iter()
            .map(Playlist::try_from)
            .collect()
    }

    /// One playlist by id, `None` when unknown (`playlist`).
    pub async fn playlist(&self, id: &PlaylistId) -> Result<Option<Playlist>, ClientError> {
        self.post_and_decode::<Option<PlaylistObject>>(crate::documents::PLAYLIST_QUERY, json!({ "id": id }), "playlist")
            .await?
            .map(Playlist::try_from)
            .transpose()
    }

    /// All configured playlist rotations (`rotations`).
    pub async fn rotations(&self) -> Result<Vec<PlaylistRotation>, ClientError> {
        Ok(self
            .post_and_decode::<Vec<RotationObject>>(crate::documents::ROTATIONS, json!({}), "rotations")
            .await?
            .into_iter()
            .map(PlaylistRotation::from)
            .collect())
    }

    /// All configured scenes, wire projection without `layer`
    /// (`scenes`).
    pub async fn scenes(&self) -> Result<Vec<SceneView>, ClientError> {
        self.post_and_decode::<Vec<SceneObject>>(crate::documents::SCENES, json!({}), "scenes")
            .await?
            .into_iter()
            .map(SceneView::try_from)
            .collect()
    }

    /// The current playback state (`playback`).
    pub async fn playback(&self) -> Result<PlaybackState, ClientError> {
        Ok(self
            .post_and_decode::<Screaming<PlaybackState>>(crate::documents::PLAYBACK, json!({}), "playback")
            .await?
            .0)
    }

    /// The current lifecycle state (`lifecycle`).
    pub async fn lifecycle(&self) -> Result<LifecycleState, ClientError> {
        Ok(self
            .post_and_decode::<Screaming<LifecycleState>>(crate::documents::LIFECYCLE, json!({}), "lifecycle")
            .await?
            .0)
    }

    // ---- mutations ----

    /// Resume playback (`play`).
    pub async fn play(&self) -> Result<Applied, ClientError> {
        self.apply(crate::documents::PLAY, json!({}), "play").await
    }

    /// Pause playback (`pause`).
    pub async fn pause(&self) -> Result<Applied, ClientError> {
        self.apply(crate::documents::PAUSE, json!({}), "pause").await
    }

    /// Stop playback (`stop`).
    pub async fn stop(&self) -> Result<Applied, ClientError> {
        self.apply(crate::documents::STOP, json!({}), "stop").await
    }

    /// Advance to the next item (`next`).
    pub async fn next(&self) -> Result<Applied, ClientError> {
        self.apply(crate::documents::NEXT, json!({}), "next").await
    }

    /// Go back to the previous item (`previous`).
    pub async fn previous(&self) -> Result<Applied, ClientError> {
        self.apply(crate::documents::PREVIOUS, json!({}), "previous").await
    }

    /// Jump to a specific item by id (`select`).
    pub async fn select(&self, id: &WallpaperId) -> Result<Applied, ClientError> {
        self.apply(crate::documents::SELECT, json!({ "id": id }), "select").await
    }

    /// Switch the active scene (`setScene`).
    pub async fn set_scene(&self, id: &SceneId) -> Result<Applied, ClientError> {
        self.apply(crate::documents::SET_SCENE, json!({ "id": id }), "setScene").await
    }

    /// Switch the active playlist (`setPlaylist`).
    pub async fn set_playlist(&self, id: &PlaylistId) -> Result<Applied, ClientError> {
        self.apply(crate::documents::SET_PLAYLIST, json!({ "id": id }), "setPlaylist").await
    }

    /// Start or stop a named playlist rotation (`setRotation`).
    pub async fn set_rotation(&self, name: &RotationName, enabled: bool) -> Result<Applied, ClientError> {
        self.apply(crate::documents::SET_ROTATION, json!({ "name": name, "enabled": enabled }), "setRotation")
            .await
    }

    /// Set the content orientation - seat-bound or absolute degrees
    /// (`setOrientation`).
    pub async fn set_orientation(&self, orientation: SceneOrientation) -> Result<Applied, ClientError> {
        self.apply(
            crate::documents::SET_ORIENTATION,
            json!({ "orientation": OrientationInput::from(orientation) }),
            "setOrientation",
        )
        .await
    }

    /// Show or hide the surface (`setVisible`).
    pub async fn set_visible(&self, visible: bool) -> Result<Applied, ClientError> {
        self.apply(crate::documents::SET_VISIBLE, json!({ "visible": visible }), "setVisible").await
    }

    /// Suspend the engine: teardown of the render surfaces, frozen
    /// clock (`suspend`).
    pub async fn suspend(&self) -> Result<Applied, ClientError> {
        self.apply(crate::documents::SUSPEND, json!({}), "suspend").await
    }

    /// Resume the engine after a suspend (`resume`).
    pub async fn resume(&self) -> Result<Applied, ClientError> {
        self.apply(crate::documents::RESUME, json!({}), "resume").await
    }

    /// Set the video volume, `0.0`..=`1.0` (`setVolume`).
    pub async fn set_volume(&self, volume: Volume) -> Result<Applied, ClientError> {
        self.apply(crate::documents::SET_VOLUME, json!({ "volume": volume }), "setVolume").await
    }

    /// Set the image fit mode (`setFitMode`).
    pub async fn set_fit_mode(&self, fit: FitMode) -> Result<Applied, ClientError> {
        self.apply(crate::documents::SET_FIT_MODE, json!({ "fit": Screaming(fit) }), "setFitMode").await
    }

    /// Set the item transition kind (`setTransition` - kind only;
    /// the duration is scene config, not a command).
    pub async fn set_transition(&self, kind: TransitionKind) -> Result<Applied, ClientError> {
        self.apply(crate::documents::SET_TRANSITION, json!({ "kind": Screaming(kind) }), "setTransition")
            .await
    }

    /// Replace the parameters of every `effect` item in `playlist`
    /// (`setEffectParams` - `params` is the free-form parameter
    /// object).
    pub async fn set_effect_params(&self, playlist: &PlaylistId, params: serde_json::Value) -> Result<Applied, ClientError> {
        self.apply(crate::documents::SET_EFFECT_PARAMS, json!({ "playlist": playlist, "params": params }), "setEffectParams")
            .await
    }

    /// Create or update a playlist; the id derives from
    /// `playlist.name` server-side (`upsertPlaylist`).
    pub async fn upsert_playlist(&self, playlist: &Playlist) -> Result<Applied, ClientError> {
        self.apply(crate::documents::UPSERT_PLAYLIST, json!({ "playlist": PlaylistInput::from(playlist) }), "upsertPlaylist")
            .await
    }

    /// Remove a playlist by id (`removePlaylist`).
    pub async fn remove_playlist(&self, id: &PlaylistId) -> Result<Applied, ClientError> {
        self.apply(crate::documents::REMOVE_PLAYLIST, json!({ "id": id }), "removePlaylist").await
    }

    /// Create or update a scene; the id derives from `scene.name`
    /// server-side and `scene.layer` has no wire binding and is
    /// dropped (`upsertScene`).
    pub async fn upsert_scene(&self, scene: &Scene) -> Result<Applied, ClientError> {
        self.apply(crate::documents::UPSERT_SCENE, json!({ "scene": SceneInput::from(scene) }), "upsertScene")
            .await
    }

    /// Remove a scene by id (`removeScene`).
    pub async fn remove_scene(&self, id: &SceneId) -> Result<Applied, ClientError> {
        self.apply(crate::documents::REMOVE_SCENE, json!({ "id": id }), "removeScene").await
    }

    /// Persist the current configuration to disk (`saveConfig`).
    pub async fn save_config(&self) -> Result<Applied, ClientError> {
        self.apply(crate::documents::SAVE_CONFIG, json!({}), "saveConfig").await
    }

    /// Reload the configuration from disk (`reload`).
    pub async fn reload(&self) -> Result<Applied, ClientError> {
        self.apply(crate::documents::RELOAD, json!({}), "reload").await
    }

    // ---- subscriptions ----

    /// The domain-event stream (`wallpaperEvents`). `kinds` filters
    /// to the listed event kinds; `None` receives all events. A slow
    /// subscription yields `WallpaperEvent`s with `kind == Lagged`
    /// (check `skipped()`) instead of silently losing events.
    pub async fn wallpaper_events(
        &self,
        kinds: Option<Vec<EventKind>>,
    ) -> Result<impl Stream<Item = Result<WallpaperEvent, ClientError>> + 'static, ClientError> {
        subscribe::<WallpaperEvent>(
            &self.endpoint,
            "wallpaperEvents",
            json!({ "query": crate::documents::WALLPAPER_EVENTS, "variables": { "kinds": kinds } }),
        )
        .await
    }

    /// The engine snapshot stream (`stateChanged`): yields the
    /// current snapshot first, then every published update (command
    /// applications, ticks and item advances).
    pub async fn state_changed(&self) -> Result<impl Stream<Item = Result<Snapshot, ClientError>> + 'static, ClientError> {
        let stream = subscribe::<SnapshotObject>(&self.endpoint, "stateChanged", json!({ "query": crate::documents::STATE_CHANGED, "variables": {} })).await?;
        Ok(stream.map(|item| item.and_then(Snapshot::try_from)))
    }
}
