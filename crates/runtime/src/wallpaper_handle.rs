use crate::Confirmed;
use crate::DispatchError;
use crate::command_envelope::CommandEnvelope;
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
    /// the engine task through it (wrapped in an acknowledgement
    /// envelope so `send_confirmed` correlates confirmations).
    commands: mpsc::Sender<CommandEnvelope>,
    /// Renderer end-signal channel (video EOS, animation end).
    item_end: mpsc::Sender<()>,
}

impl WallpaperHandle {
    /// Creates the consumer-side channel ends - called by
    /// [`crate::WallpaperRuntime::with_engine`], which pairs the halves.
    pub(super) fn new(
        events: broadcast::Sender<DomainEvent>,
        snapshot: watch::Receiver<WallpaperSnapshot>,
        commands: mpsc::Sender<CommandEnvelope>,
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
    /// Fire-and-forget: the acknowledgement is dropped. The error
    /// carries the rejected command back, boxed to keep `Result`
    /// small (`WallpaperCommand` is a large enum).
    pub async fn send_command(&self, command: WallpaperCommand) -> Result<(), Box<SendError<WallpaperCommand>>> {
        let (envelope, _ack) = CommandEnvelope::new(command);
        self.commands
            .send(envelope)
            .await
            .map_err(|SendError(envelope)| Box::new(SendError(envelope.command)))
    }

    /// Non-blocking variant of [`Self::send_command`] - the GUI's
    /// synchronous callbacks use this.
    pub fn try_send_command(&self, command: WallpaperCommand) -> Result<(), Box<TrySendError<WallpaperCommand>>> {
        let (envelope, _ack) = CommandEnvelope::new(command);
        self.commands.try_send(envelope).map_err(|error| {
            Box::new(match error {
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
    /// The subscription is taken *before* the send, so nothing can be
    /// missed; the first [`DomainEvent`] accepted by `matches` on the
    /// way to the ack is captured. Commands that apply without
    /// emitting (a no-op `SetRotation`, an unchanged
    /// `SetOrientation`) still ack and return `event: None`. A
    /// rejected command surfaces as
    /// [`DispatchError::Rejected`]; `Lag` on the broadcast is
    /// skipped - the matcher only cares about the confirming event.
    ///
    /// Unlike a snapshot-flip wait, the ack is correlated to *this*
    /// command - a concurrent tick publish can not confirm early.
    pub async fn send_confirmed(&self, command: WallpaperCommand, matches: impl Fn(&DomainEvent) -> bool) -> Result<Confirmed, DispatchError> {
        let mut events = self.subscribe();
        let (envelope, ack) = CommandEnvelope::new(command);
        self.commands.send(envelope).await.map_err(|_| DispatchError::ChannelClosed)?;
        timeout(CONFIRM_TIMEOUT, async {
            let mut ack = std::pin::pin!(ack);
            let mut event = None;
            let applied = loop {
                tokio::select! {
                    received = events.recv() => match received {
                        Ok(candidate) if matches(&candidate) => event = Some(candidate),
                        Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
                        Err(broadcast::error::RecvError::Closed) => return Err(DispatchError::EventClosed),
                    },
                    result = &mut ack => break result,
                }
            };
            // The runtime broadcasts the events *before* it acks -
            // they may already be queued when the ack resolves, so
            // drain the receiver once more before deciding `event`
            // is `None`.
            while let Ok(candidate) = events.try_recv() {
                if event.is_none() && matches(&candidate) {
                    event = Some(candidate);
                }
            }
            match applied {
                // The runtime acks after publishing, so the latest
                // snapshot is this command's post-application state.
                Ok(Ok(())) => Ok(Confirmed {
                    event,
                    snapshot: self.snapshot(),
                }),
                Ok(Err(error)) => Err(DispatchError::Rejected(error)),
                // Ack dropped unanswered - the runtime task ended.
                Err(_) => Err(DispatchError::ChannelClosed),
            }
        })
        .await
        .map_err(|_| DispatchError::Timeout(CONFIRM_TIMEOUT))?
    }
}
