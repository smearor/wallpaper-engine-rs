//! The bridge between the GTK main loop and the tokio-hosted
//! `WallpaperClient`.
//!
//! GTK widgets queue [`ClientRequest`] batches; a dedicated tokio
//! thread executes them in order against the daemon and pushes
//! [`BridgeEvent`]s (snapshots, batch results, failures, reconnects)
//! back over an `async_channel` that the app drains inside
//! `glib::MainContext::spawn_local`. The `stateChanged` subscription
//! reconnects with a bounded backoff when the daemon drops.

use async_channel::Receiver;
use async_channel::Sender;
use futures_util::StreamExt;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::sync::mpsc::UnboundedReceiver;
use tracing::error;
use tracing::warn;
use wallpaper_engine_client::Applied;
use wallpaper_engine_client::ClientError;
use wallpaper_engine_client::Endpoint;
use wallpaper_engine_client::Snapshot;
use wallpaper_engine_client::WallpaperClient;
use wallpaper_engine_client::model::FitMode;
use wallpaper_engine_client::model::Playlist;
use wallpaper_engine_client::model::PlaylistId;
use wallpaper_engine_client::model::RotationName;
use wallpaper_engine_client::model::SceneId;
use wallpaper_engine_client::model::TransitionKind;
use wallpaper_engine_client::model::Volume;

/// One engine operation, queued from the GTK side. A batch is a
/// `Vec<ClientRequest>` executed in order, stopping at the first
/// failure - "Apply & Save" is `[Upsert*, SaveConfig]`.
#[derive(Debug)]
pub enum ClientRequest {
    /// `play`
    Play,
    /// `pause`
    Pause,
    /// `stop`
    Stop,
    /// `next`
    Next,
    /// `previous`
    Previous,
    /// `setScene(id)`
    SetScene(SceneId),
    /// `setPlaylist(id)`
    SetPlaylist(PlaylistId),
    /// `setRotation(name, enabled)`
    SetRotation(RotationName, bool),
    /// `setVisible(visible)`
    SetVisible(bool),
    /// `suspend`
    Suspend,
    /// `resume`
    Resume,
    /// `setVolume(volume)`
    SetVolume(Volume),
    /// `setFitMode(fit)`
    SetFitMode(FitMode),
    /// `setTransition(kind)`
    SetTransition(TransitionKind),
    /// `upsertPlaylist(playlist)`
    UpsertPlaylist(Box<Playlist>),
    /// `removePlaylist(id)`
    RemovePlaylist(PlaylistId),
    /// `upsertScene(scene)` - the model scene; `layer` has no wire
    /// binding and is dropped server-side.
    UpsertScene(Box<wallpaper_engine_client::model::Scene>),
    /// `removeScene(id)`
    RemoveScene(SceneId),
    /// `saveConfig`
    SaveConfig,
    /// `reload`
    Reload,
}

impl ClientRequest {
    /// Whether a successful application mutates the runtime
    /// configuration (marks the app dirty until `SaveConfig`).
    fn mutates_config(&self) -> bool {
        matches!(self, Self::UpsertPlaylist(_) | Self::RemovePlaylist(_) | Self::UpsertScene(_) | Self::RemoveScene(_))
    }

    /// Whether a successful application persists (or discards back
    /// to) the on-disk configuration - either clears the dirty mark.
    fn persists(&self) -> bool {
        matches!(self, Self::SaveConfig | Self::Reload)
    }

    async fn execute(&self, client: &WallpaperClient) -> Result<Applied, ClientError> {
        match self {
            Self::Play => client.play().await,
            Self::Pause => client.pause().await,
            Self::Stop => client.stop().await,
            Self::Next => client.next().await,
            Self::Previous => client.previous().await,
            Self::SetScene(id) => client.set_scene(id).await,
            Self::SetPlaylist(id) => client.set_playlist(id).await,
            Self::SetRotation(name, enabled) => client.set_rotation(name, *enabled).await,
            Self::SetVisible(visible) => client.set_visible(*visible).await,
            Self::Suspend => client.suspend().await,
            Self::Resume => client.resume().await,
            Self::SetVolume(volume) => client.set_volume(*volume).await,
            Self::SetFitMode(fit) => client.set_fit_mode(*fit).await,
            Self::SetTransition(kind) => client.set_transition(*kind).await,
            Self::UpsertPlaylist(playlist) => client.upsert_playlist(playlist.as_ref()).await,
            Self::RemovePlaylist(id) => client.remove_playlist(id).await,
            Self::UpsertScene(scene) => client.upsert_scene(scene.as_ref()).await,
            Self::RemoveScene(id) => client.remove_scene(id).await,
            Self::SaveConfig => client.save_config().await,
            Self::Reload => client.reload().await,
        }
    }
}

/// What the tokio side reports back to the GTK loop.
pub enum BridgeEvent {
    /// A fresh engine snapshot - from `stateChanged` or as the
    /// post-application snapshot of a batch step.
    Snapshot(Box<Snapshot>),
    /// A batch completed; `mutated`/`saved` track the dirty state.
    Applied { mutated: bool, saved: bool },
    /// A batch aborted; carries the daemon's error text.
    Failed(String),
    /// The `stateChanged` subscription dropped; a reconnect with
    /// backoff is in progress.
    Disconnected,
}

/// The GTK-side handle; `Clone` shares the same underlying queue.
#[derive(Clone)]
pub struct ClientBridge {
    requests: mpsc::UnboundedSender<Vec<ClientRequest>>,
}

impl ClientBridge {
    /// Spawns the tokio runtime thread and returns the bridge plus
    /// the event stream for the glib side.
    pub fn spawn(endpoint: Endpoint) -> (Self, Receiver<BridgeEvent>) {
        let (request_tx, request_rx) = mpsc::unbounded_channel::<Vec<ClientRequest>>();
        let (event_tx, event_rx) = async_channel::unbounded::<BridgeEvent>();
        if let Err(spawn_error) = std::thread::Builder::new()
            .name("config-gui-client".to_string())
            .spawn(move || match tokio::runtime::Runtime::new() {
                Ok(runtime) => runtime.block_on(run(endpoint, request_rx, event_tx)),
                Err(runtime_error) => error!(%runtime_error, "failed to start the client runtime"),
            })
        {
            error!(%spawn_error, "failed to spawn the client thread");
        }
        (Self { requests: request_tx }, event_rx)
    }

    /// Queues a batch for sequential execution on the daemon.
    pub fn send(&self, requests: Vec<ClientRequest>) {
        if self.requests.send(requests).is_err() {
            warn!("client thread gone - request dropped");
        }
    }
}

/// Delay before the next `stateChanged` reconnect: linear 2s steps
/// capped at 10s.
fn reconnect_delay(attempt: u32) -> Duration {
    Duration::from_secs(2 * u64::from(attempt.min(4) + 1))
}

async fn run(endpoint: Endpoint, mut requests: UnboundedReceiver<Vec<ClientRequest>>, events: Sender<BridgeEvent>) {
    let client = WallpaperClient::new(endpoint);
    let mut attempt = 0u32;
    loop {
        if let Ok(mut stream) = client.state_changed().await {
            attempt = 0;
            'connected: loop {
                tokio::select! {
                    item = stream.next() => match item {
                        Some(Ok(snapshot)) => {
                            if events.send(BridgeEvent::Snapshot(Box::new(snapshot))).await.is_err() {
                                return;
                            }
                        }
                        Some(Err(error)) => {
                            warn!(%error, "stateChanged stream error - reconnecting");
                            break 'connected;
                        }
                        None => break 'connected,
                    },
                    batch = requests.recv() => match batch {
                        Some(batch) => {
                            if !execute_batch(&client, batch, &events).await {
                                return;
                            }
                        }
                        None => return,
                    },
                }
            }
        }
        if events.send(BridgeEvent::Disconnected).await.is_err() {
            return;
        }
        tokio::time::sleep(reconnect_delay(attempt)).await;
        attempt = attempt.saturating_add(1);
    }
}

/// Runs `batch` in order; `false` means the GTK side dropped the
/// event channel (app shutting down) - `true` means keep serving.
async fn execute_batch(client: &WallpaperClient, batch: Vec<ClientRequest>, events: &Sender<BridgeEvent>) -> bool {
    let mut mutated = false;
    let mut saved = false;
    for request in &batch {
        match request.execute(client).await {
            Ok(applied) => {
                mutated |= request.mutates_config();
                saved |= request.persists();
                if events.send(BridgeEvent::Snapshot(Box::new(applied.snapshot))).await.is_err() {
                    return false;
                }
            }
            Err(client_error) => {
                let _ = events.send(BridgeEvent::Failed(client_error.to_string())).await;
                return true;
            }
        }
    }
    events.send(BridgeEvent::Applied { mutated, saved }).await.is_ok()
}

/// The GTK-side mirror of the daemon: latest snapshot, dirty flag
/// and the listener registry. Listeners fire after the mirror is
/// updated, so `snapshot()`/`is_dirty()` read post-event state.
pub struct ClientState {
    inner: Rc<Inner>,
}

/// A snapshot/event listener registered via [`ClientState::listen`].
type BridgeListener = Box<dyn Fn(&BridgeEvent)>;

struct Inner {
    bridge: ClientBridge,
    snapshot: RefCell<Option<Snapshot>>,
    listeners: RefCell<Vec<BridgeListener>>,
    dirty: Cell<bool>,
}

impl ClientState {
    /// Wraps a bridge; [`dispatch`](Self::dispatch) one
    /// [`BridgeEvent`] per channel message from the glib loop.
    pub fn new(bridge: ClientBridge) -> Self {
        Self {
            inner: Rc::new(Inner {
                bridge,
                snapshot: RefCell::new(None),
                listeners: RefCell::new(Vec::new()),
                dirty: Cell::new(false),
            }),
        }
    }

    /// Updates the mirror and notifies listeners.
    pub fn dispatch(&self, event: BridgeEvent) {
        match &event {
            BridgeEvent::Snapshot(snapshot) => {
                *self.inner.snapshot.borrow_mut() = Some(snapshot.as_ref().clone());
            }
            BridgeEvent::Applied { mutated, saved } => {
                if *mutated {
                    self.inner.dirty.set(true);
                }
                if *saved {
                    self.inner.dirty.set(false);
                }
            }
            BridgeEvent::Disconnected | BridgeEvent::Failed(_) => {}
        }
        for listener in self.inner.listeners.borrow().iter() {
            listener(&event);
        }
    }

    /// Registers a listener called on every dispatched event.
    pub fn listen(&self, listener: impl Fn(&BridgeEvent) + 'static) {
        self.inner.listeners.borrow_mut().push(Box::new(listener));
    }

    /// Queues a single request.
    pub fn send(&self, request: ClientRequest) {
        self.send_batch(vec![request]);
    }

    /// Queues a batch - stops on the daemon at the first failure.
    pub fn send_batch(&self, requests: Vec<ClientRequest>) {
        self.inner.bridge.send(requests);
    }

    /// Runs `f` on the latest snapshot without cloning it.
    pub fn with_snapshot<R>(&self, f: impl FnOnce(&Snapshot) -> R) -> Option<R> {
        self.inner.snapshot.borrow().as_ref().map(f)
    }

    /// `true` while runtime config changes are not yet persisted.
    pub fn is_dirty(&self) -> bool {
        self.inner.dirty.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wallpaper_engine_client::model::SceneOrientation;

    #[test]
    fn config_mutations_mark_dirty() {
        let mut draft = wallpaper_engine_client::model::Scene::new(
            SceneId::new("a"),
            wallpaper_engine_client::model::SceneName::new("a"),
            wallpaper_engine_client::model::SceneContent::Playlist(PlaylistId::new("p")),
        );
        draft.orientation = SceneOrientation::default();
        assert!(ClientRequest::UpsertScene(Box::new(draft)).mutates_config());
        assert!(ClientRequest::RemovePlaylist(PlaylistId::new("p")).mutates_config());
        assert!(!ClientRequest::SetVisible(true).mutates_config());
        assert!(!ClientRequest::SaveConfig.mutates_config());
    }

    #[test]
    fn save_and_reload_persist() {
        assert!(ClientRequest::SaveConfig.persists());
        assert!(ClientRequest::Reload.persists());
        assert!(!ClientRequest::Play.persists());
    }

    #[test]
    fn reconnect_delay_grows_linearly_and_caps() {
        assert_eq!(reconnect_delay(0), Duration::from_secs(2));
        assert_eq!(reconnect_delay(4), Duration::from_secs(10));
        assert_eq!(reconnect_delay(100), Duration::from_secs(10));
    }

    #[test]
    fn dirty_transitions_on_dispatch() {
        let (request_tx, _request_rx) = mpsc::unbounded_channel();
        let state = ClientState::new(ClientBridge { requests: request_tx });
        assert!(!state.is_dirty());
        state.dispatch(BridgeEvent::Applied { mutated: true, saved: false });
        assert!(state.is_dirty());
        state.dispatch(BridgeEvent::Applied { mutated: false, saved: true });
        assert!(!state.is_dirty());
    }
}
