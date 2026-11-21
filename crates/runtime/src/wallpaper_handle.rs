use crate::Confirmed;
use crate::DispatchError;
use std::time::Duration;
use tokio::sync::broadcast;
use tokio::sync::mpsc;
use tokio::sync::mpsc::error::SendError;
use tokio::sync::mpsc::error::TrySendError;
use tokio::sync::watch;
use tokio::time::timeout;
use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_model::WallpaperCommand;
use wallpaper_engine_model::WallpaperSnapshot;

/// Upper bound for a command's confirming event to arrive - a
/// locally-applied command resolves within milliseconds, so this only
/// guards pathological stalls.
const CONFIRM_TIMEOUT: Duration = Duration::from_secs(5);

/// Cloneable consumer-side handle for GUI and interface crates.
///
/// Provides command sending, event subscription, snapshot access and
/// the renderer end-signal - everything a consumer needs without
/// touching the engine.
#[derive(Clone, Debug)]
pub struct WallpaperHandle {
    /// Broadcast sender for subscribing to the domain event stream.
    events: broadcast::Sender<DomainEvent>,
    /// Watch receiver for the latest snapshot (`snapshot()`,
    /// `watch_snapshot()`).
    snapshot: watch::Receiver<WallpaperSnapshot>,
    /// Sending half of the command channel - every mutation reaches
    /// the engine task through it.
    commands: mpsc::Sender<WallpaperCommand>,
    /// Renderer end-signal channel (video EOS, animation end).
    item_end: mpsc::Sender<()>,
}

impl WallpaperHandle {
    /// Creates the consumer-side channel ends - called by
    /// [`crate::WallpaperRuntime::with_engine`], which pairs the halves.
    pub(super) fn new(
        events: broadcast::Sender<DomainEvent>,
        snapshot: watch::Receiver<WallpaperSnapshot>,
        commands: mpsc::Sender<WallpaperCommand>,
        item_end: mpsc::Sender<()>,
    ) -> Self {
        Self {
            events,
            snapshot,
            commands,
            item_end,
        }
    }

    /// Subscribes to the domain event stream.
    ///
    /// Each call returns an independent receiver; lagging receivers
    /// drop the oldest events.
    pub fn subscribe(&self) -> broadcast::Receiver<DomainEvent> {
        self.events.subscribe()
    }

    /// The latest published snapshot.
    pub fn snapshot(&self) -> WallpaperSnapshot {
        self.snapshot.borrow().clone()
    }

    /// Watches the snapshot for change notifications.
    pub fn watch_snapshot(&self) -> watch::Receiver<WallpaperSnapshot> {
        self.snapshot.clone()
    }

    /// Sends a command to the engine task (async).
    ///
    /// The error carries the rejected command back, boxed to keep
    /// `Result` small (`WallpaperCommand` is a large enum).
    pub async fn send_command(&self, command: WallpaperCommand) -> Result<(), Box<SendError<WallpaperCommand>>> {
        self.commands.send(command).await.map_err(Box::new)
    }

    /// Non-blocking variant of [`Self::send_command`] - the GUI's
    /// synchronous callbacks use this.
    pub fn try_send_command(&self, command: WallpaperCommand) -> Result<(), Box<TrySendError<WallpaperCommand>>> {
        self.commands.try_send(command).map_err(Box::new)
    }

    /// Renderer end-signal: the current item finished intrinsically
    /// (video EOS, animation end). Non-blocking - renderers call this
    /// from synchronous GTK callbacks; the runtime forwards it to
    /// `Engine::item_ended`, which keeps the advance logic in the
    /// engine.
    pub fn notify_item_ended(&self) {
        // A full channel means end-signals arrive faster than the
        // engine consumes them - the pending signal already covers
        // this item, so dropping extras is safe.
        let _ = self.item_end.try_send(());
    }

    /// Sends `command` and waits for the first broadcast
    /// [`DomainEvent`] accepted by `matches`, then for the snapshot
    /// flip that follows it - honest confirmation semantics for
    /// interface mutations instead of fire-and-forget.
    ///
    /// The subscription and watch clone are taken *before* the send,
    /// so the confirming event and the resulting snapshot update can
    /// not be missed. `Lag` on the broadcast is skipped silently here;
    /// the matcher only cares about the confirming event.
    pub async fn send_confirmed(&self, command: WallpaperCommand, matches: impl Fn(&DomainEvent) -> bool) -> Result<Confirmed, DispatchError> {
        let mut events = self.subscribe();
        let mut snapshots = self.watch_snapshot();
        self.send_command(command).await.map_err(|_| DispatchError::ChannelClosed)?;
        let event = match timeout(CONFIRM_TIMEOUT, async {
            loop {
                match events.recv().await {
                    Ok(event) if matches(&event) => return Some(event),
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => return None,
                }
            }
        })
        .await
        {
            Err(_) => return Err(DispatchError::Timeout(CONFIRM_TIMEOUT)),
            Ok(None) => return Err(DispatchError::EventClosed),
            Ok(Some(event)) => event,
        };
        // The runtime publishes the snapshot right after the events of
        // the same command; waiting for the flip guarantees
        // post-mutation state on reads.
        let _ = timeout(CONFIRM_TIMEOUT, snapshots.changed()).await;
        Ok(Confirmed {
            event,
            snapshot: snapshots.borrow_and_update().clone(),
        })
    }
}
