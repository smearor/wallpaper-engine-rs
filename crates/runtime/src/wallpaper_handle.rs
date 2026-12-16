use crate::Confirmed;
use crate::DispatchError;
use crate::WallpaperEnvelope;
use smearor_commons_daemon::CommandEnvelope;
use smearor_commons_daemon::RuntimeHandle;
use tokio::sync::broadcast;
use tokio::sync::mpsc;
use tokio::sync::mpsc::error::SendError;
use tokio::sync::mpsc::error::TrySendError;
use tokio::sync::watch;
use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_model::WallpaperCommand;
use wallpaper_engine_model::WallpaperSnapshot;

/// Cloneable consumer-side handle for GUI and interface crates.
///
/// A wrapper around the shared
/// [`RuntimeHandle<DomainEvent, WallpaperSnapshot, WallpaperEnvelope>`]:
/// command sending, event subscription, snapshot access and
/// confirmed-dispatch semantics delegate to it; the renderer
/// end-signal channel stays a wrapper field the generic handle does
/// not know.
#[derive(Clone)]
pub struct WallpaperHandle {
    /// The shared handle trio: events, snapshot and the envelope
    /// command channel.
    inner: RuntimeHandle<DomainEvent, WallpaperSnapshot, WallpaperEnvelope>,
    /// Renderer end-signal channel (video EOS, animation end).
    item_end: mpsc::Sender<()>,
}

impl WallpaperHandle {
    /// Creates the consumer-side channel ends - called by
    /// [`crate::WallpaperRuntime::with_engine`], which pairs the halves.
    pub(super) fn new(inner: RuntimeHandle<DomainEvent, WallpaperSnapshot, WallpaperEnvelope>, item_end: mpsc::Sender<()>) -> Self {
        Self { inner, item_end }
    }

    /// Subscribes to the domain event stream.
    ///
    /// Each call returns an independent receiver; lagging receivers
    /// drop the oldest events.
    pub fn subscribe(&self) -> broadcast::Receiver<DomainEvent> {
        self.inner.subscribe()
    }

    /// The latest published snapshot.
    pub fn snapshot(&self) -> WallpaperSnapshot {
        self.inner.snapshot()
    }

    /// Watches the snapshot for change notifications.
    pub fn watch_snapshot(&self) -> watch::Receiver<WallpaperSnapshot> {
        self.inner.watch_snapshot()
    }

    /// Sends a command to the engine task (async).
    ///
    /// Fire-and-forget: the acknowledgement is dropped. The error
    /// carries the rejected command back, boxed to keep `Result`
    /// small (`WallpaperCommand` is a large enum).
    pub async fn send_command(&self, command: WallpaperCommand) -> Result<(), Box<SendError<WallpaperCommand>>> {
        let (envelope, _ack) = CommandEnvelope::new(command);
        self.inner.send_command(envelope).await.map_err(|error| Box::new(SendError(error.0.command)))
    }

    /// Non-blocking variant of [`Self::send_command`] - the GUI's
    /// synchronous callbacks use this.
    pub fn try_send_command(&self, command: WallpaperCommand) -> Result<(), Box<TrySendError<WallpaperCommand>>> {
        let (envelope, _ack) = CommandEnvelope::new(command);
        self.inner.try_send_command(envelope).map_err(|error| {
            Box::new(match *error {
                TrySendError::Full(envelope) => TrySendError::Full(envelope.command),
                TrySendError::Closed(envelope) => TrySendError::Closed(envelope.command),
            })
        })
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

    /// Sends `command` and waits for the runtime's acknowledgement:
    /// the command was applied (or rejected), its events broadcast
    /// and its snapshot published - honest confirmation semantics for
    /// interface mutations instead of fire-and-forget.
    ///
    /// Delegates to [`RuntimeHandle::send_acked`]: the ack is the
    /// confirmation - correlated to *this* command, so a concurrent
    /// tick publish can not confirm early - and the first
    /// [`DomainEvent`] accepted by `matches` on the way to the ack
    /// rides along. Commands that apply without emitting (a no-op
    /// `SetRotation`, an unchanged `SetOrientation`) still ack and
    /// return `event: None`. A rejected command surfaces as
    /// [`DispatchError::Rejected`].
    pub async fn send_confirmed(&self, command: WallpaperCommand, matches: impl Fn(&DomainEvent) -> bool) -> Result<Confirmed, DispatchError> {
        self.inner.send_acked(command, matches).await
    }
}
