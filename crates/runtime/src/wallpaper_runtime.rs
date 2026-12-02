use crate::WallpaperHandle;
use crate::command_envelope::CommandEnvelope;
use tokio::sync::broadcast;
use tokio::sync::mpsc;
use tokio::sync::watch;
use tokio::time::Instant;
use tracing::warn;
use wallpaper_engine_engine::Engine;
use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_model::WallpaperSnapshot;

/// Default capacity of the broadcast event channel.
///
/// Lagging receivers drop the oldest events (`RecvError::Lagged`); a
/// full channel never blocks the engine task.
pub const EVENT_CHANNEL_CAPACITY: usize = 256;

/// Capacity of the command channel back to the engine task.
pub const COMMAND_CHANNEL_CAPACITY: usize = 64;

/// Capacity of the renderer end-signal channel - end signals only
/// carry "the current item finished", so a few slots suffice.
const ITEM_END_CHANNEL_CAPACITY: usize = 8;

/// Daemon-side runtime: owns the [`Engine`], applies commands and
/// publishes events/snapshots.
///
/// Created once per daemon; the cloneable [`WallpaperHandle`] is
/// handed to the GUI and interface servers. `run`/`spawn` consume the
/// runtime into the engine task.
///
/// The runtime is the engine's clock: `Engine::next_due` yields the
/// `Instant` the next item/rotation deadline falls on, armed as a
/// `sleep_until` select arm. A suspended engine returns `None` - the
/// arm stays pending and the clock effectively freezes.
pub struct WallpaperRuntime {
    /// The authoritative headless state machine.
    engine: Engine,
    /// Receiving half of the command channel - drained by the loop.
    commands: mpsc::Receiver<CommandEnvelope>,
    /// Receiving half of the renderer end-signal channel.
    item_end: mpsc::Receiver<()>,
    /// Broadcast channel for `DomainEvent`s.
    events: broadcast::Sender<DomainEvent>,
    /// Watch channel carrying the latest snapshot.
    snapshot: watch::Sender<WallpaperSnapshot>,
}

impl WallpaperRuntime {
    /// Creates the runtime/handle pair for `engine`.
    pub fn with_engine(engine: Engine) -> (Self, WallpaperHandle) {
        let (commands_tx, commands) = mpsc::channel(COMMAND_CHANNEL_CAPACITY);
        let (item_end_tx, item_end) = mpsc::channel(ITEM_END_CHANNEL_CAPACITY);
        let (events, _) = broadcast::channel(EVENT_CHANNEL_CAPACITY);
        let (snapshot_tx, snapshot) = watch::channel(engine.snapshot());
        let runtime = Self {
            engine,
            commands,
            item_end,
            events: events.clone(),
            snapshot: snapshot_tx,
        };
        (runtime, WallpaperHandle::new(events, snapshot, commands_tx, item_end_tx))
    }

    /// Runs the engine task until the command channel closes (all
    /// handles dropped).
    pub async fn run(mut self) {
        let mut due = self.next_due();
        loop {
            tokio::select! {
                envelope = self.commands.recv() => {
                    match envelope {
                        Some(envelope) => {
                            let now = Instant::now().into_std();
                            let ack = match self.engine.apply(&envelope.command, now) {
                                Ok(events) => {
                                    self.publish(events);
                                    Ok(())
                                }
                                Err(error) => {
                                    warn!(%error, "wallpaper command rejected");
                                    Err(error)
                                }
                            };
                            // The ack resolves after publish, so a
                            // `send_confirmed` sees the events and the
                            // snapshot of its own application.
                            let _ = envelope.ack.send(ack);
                        }
                        None => break,
                    }
                }
                ended = self.item_end.recv() => {
                    if ended.is_none() {
                        break;
                    }
                    let events = self.engine.item_ended(Instant::now().into_std());
                    self.publish(events);
                }
                () = Self::deadline(due) => {
                    let events = self.engine.tick(Instant::now().into_std());
                    self.publish(events);
                }
            }
            due = self.next_due();
        }
    }

    /// Spawns [`Self::run`] on the current tokio runtime.
    pub fn spawn(self) -> tokio::task::JoinHandle<()> {
        tokio::spawn(self.run())
    }

    /// Publishes the events of one application plus the resulting
    /// snapshot; empty event lists still refresh the snapshot (some
    /// commands mutate without emitting, e.g. a no-op `SetRotation`).
    fn publish(&self, events: Vec<DomainEvent>) {
        for event in &events {
            // Receivers may lag or be absent - not an error.
            let _ = self.events.send(event.clone());
        }
        let _ = self.snapshot.send(self.engine.snapshot());
    }

    /// The next deadline as a tokio `Instant`, or `None` while the
    /// engine is suspended/nothing is time-driven.
    ///
    /// `Instant::now().into_std()` keeps the engine on the tokio
    /// clock - under `start_paused` test time the injected `now`
    /// freezes with the driver instead of following wall time.
    fn next_due(&self) -> Option<Instant> {
        self.engine.next_due(Instant::now().into_std()).map(Instant::from_std)
    }

    /// Waits for the deadline, or pends forever when none is armed -
    /// keeps the `select!` branch disabled without polling.
    async fn deadline(deadline: Option<Instant>) {
        match deadline {
            Some(deadline) => tokio::time::sleep_until(deadline).await,
            None => std::future::pending().await,
        }
    }
}
