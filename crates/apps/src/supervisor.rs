//! `ApplicationSupervisor` - the reconcile loop keeping the desired
//! external surface (application or photo-book) in sync with the
//! engine snapshot.

use crate::ApplicationSpec;
use crate::Desired;
use crate::PhotoBookSpec;
use crate::SupervisorHandle;
use crate::SupervisorOptions;
use crate::monitor_event::MonitorEvent;
use crate::photo_book::PhotoBookController;
use crate::process_manager::ProcessManagerBus;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::sync::oneshot;
use tokio::time::MissedTickBehavior;
use tracing::debug;
use tracing::info;
use tracing::warn;
use wallpaper_engine_model::PlaybackState;
use wallpaper_engine_model::WallpaperSnapshot;
use wallpaper_engine_runtime::WallpaperHandle;

/// The periodic re-verification cadence - complements the
/// signal-driven reactions for missed signals and drift.
const RESCAN_INTERVAL: Duration = Duration::from_secs(10);

/// Buffered process-manager signal capacity per reconcile burst.
const MONITOR_CHANNEL_CAPACITY: usize = 32;

/// Reconciles the wallpaper snapshot with externally rendered
/// sources.
///
/// Spawn it on the engine's Tokio runtime; it watches
/// [`WallpaperHandle::watch_snapshot`], reacts to process-manager
/// exit signals and periodically re-verifies. Reconciliation:
///
/// - `Application` items are spawned (idempotent, auto-restart)
///   through the process manager and stopped on change/deactivation.
/// - `PhotoBook` items ensure the daemon answers its endpoint
///   (spawned through the process manager otherwise), apply the
///   item overrides and mirror lifecycle (`suspend`/`resume`) and
///   playback (`pause`/`play`).
/// - Any other source (or a hidden/suspended engine) tears the
///   external surface down.
pub struct ApplicationSupervisor {
    /// The engine's snapshot/command handle.
    handle: WallpaperHandle,
    /// Endpoint and spawn tunables.
    options: SupervisorOptions,
    /// Lazily connected D-Bus facade (`None` until first use;
    /// retried while the daemon is down).
    process_manager: Option<ProcessManagerBus>,
    /// The photo-book GraphQL driver.
    photo_book: PhotoBookController,
    /// The currently activated external surface.
    active: Option<Desired>,
    /// Forwarding channel end kept for (re)subscription after a
    /// process-manager (re)connect.
    monitor_tx: mpsc::Sender<MonitorEvent>,
}

impl ApplicationSupervisor {
    /// Spawns the supervisor task on the current Tokio runtime and
    /// returns its shutdown handle.
    pub fn spawn(handle: WallpaperHandle, options: SupervisorOptions) -> SupervisorHandle {
        let (monitor_tx, monitor_rx) = mpsc::channel(MONITOR_CHANNEL_CAPACITY);
        let (shutdown_tx, shutdown_rx) = oneshot::channel();
        let supervisor = Self {
            photo_book: PhotoBookController::new(options.photo_book_endpoint.clone()),
            handle,
            options,
            process_manager: None,
            active: None,
            monitor_tx,
        };
        SupervisorHandle::new(shutdown_tx, tokio::spawn(supervisor.run(monitor_rx, shutdown_rx)))
    }

    /// The reconcile loop: snapshot changes, process-manager
    /// signals and the rescan tick fold into `reconcile`; the
    /// shutdown signal ends the loop and tears down the active
    /// surface.
    async fn run(mut self, mut monitor_rx: mpsc::Receiver<MonitorEvent>, mut shutdown: oneshot::Receiver<()>) {
        info!("application supervisor started");
        let mut snapshots = self.handle.watch_snapshot();
        let mut tick = tokio::time::interval(RESCAN_INTERVAL);
        tick.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                changed = snapshots.changed() => {
                    if changed.is_err() {
                        debug!("engine snapshot feed closed - stopping supervisor");
                        break;
                    }
                    let snapshot = snapshots.borrow_and_update().clone();
                    self.reconcile(&snapshot, false).await;
                }
                event = monitor_rx.recv() => {
                    match event {
                        Some(MonitorEvent::Stopped(data)) => {
                            debug!(label = %data.label, "supervised process stopped");
                        }
                        Some(MonitorEvent::Crashed(data)) => {
                            warn!(label = %data.label, "supervised process crashed");
                        }
                        Some(MonitorEvent::Failed(data)) => {
                            warn!(label = %data.label, "supervised process failed");
                        }
                        None => continue,
                    }
                    let snapshot = snapshots.borrow().clone();
                    self.reconcile(&snapshot, true).await;
                }
                _ = tick.tick() => {
                    let snapshot = snapshots.borrow().clone();
                    self.reconcile(&snapshot, true).await;
                }
                _ = &mut shutdown => break,
            }
        }
        self.deactivate_all().await;
        info!("application supervisor stopped");
    }

    /// Folds `snapshot` into the external-surface state. `verify`
    /// (signal or tick driven) re-checks an already-activated
    /// surface instead of trusting the remembered state.
    async fn reconcile(&mut self, snapshot: &WallpaperSnapshot, verify: bool) {
        let paused = snapshot.playback != PlaybackState::Playing;
        match Desired::from_snapshot(snapshot) {
            None => {
                self.deactivate_all().await;
                self.sweep(None).await;
            }
            Some(Desired::Application(spec)) => {
                if self.active.as_ref() != Some(&Desired::Application(spec.clone())) {
                    self.deactivate_all().await;
                    self.start_application(spec.clone()).await;
                } else if verify {
                    self.verify_application(&spec).await;
                }
                self.sweep(Some(spec.label())).await;
            }
            Some(Desired::PhotoBook(spec)) => {
                if self.active.as_ref() != Some(&Desired::PhotoBook(spec.clone())) {
                    self.deactivate_all().await;
                }
                self.activate_photo_book(spec, paused, verify).await;
                self.sweep(None).await;
            }
        }
    }

    /// Stops stray records under our namespace - the photo-book
    /// label is always kept (a suspended daemon stays available
    /// for the next activation); `keep_app` additionally spares the
    /// currently demanded application label. No-op until the bus
    /// was needed once.
    async fn sweep(&mut self, keep_app: Option<&str>) {
        let Some(bus) = self.process_manager.as_ref() else { return };
        let mut keep = vec![bus.scoped_label("photo-book")];
        if let Some(app) = keep_app {
            keep.push(bus.scoped_label(app));
        }
        if let Err(error) = bus.stop_except(&keep).await {
            debug!(%error, "stray-process sweep failed");
        }
    }

    /// The lazily connected process-manager facade; each connect
    /// resubscribes the signal forwarding.
    async fn process_manager(&mut self) -> Result<&ProcessManagerBus, crate::AppsError> {
        if self.process_manager.is_none() {
            let bus = ProcessManagerBus::connect().await?;
            bus.forward_signals(self.monitor_tx.clone()).await;
            self.process_manager = Some(bus);
        }
        self.process_manager.as_ref().ok_or(crate::AppsError::BusNotConnected)
    }

    /// Spawns the application wallpaper (idempotent) and remembers
    /// it as active.
    async fn start_application(&mut self, spec: ApplicationSpec) {
        let result = match self.process_manager().await {
            Ok(bus) => bus.ensure_application(&spec).await,
            Err(error) => Err(error),
        };
        match result {
            Ok(()) => self.active = Some(Desired::Application(spec)),
            Err(error) => warn!(%error, app = spec.label(), "failed to start application wallpaper"),
        }
    }

    /// Re-verifies the active application wallpaper - the
    /// process manager's restart policy normally covers crashes,
    /// this catches missed signals and daemon restarts.
    async fn verify_application(&mut self, spec: &ApplicationSpec) {
        match self.process_manager().await {
            Ok(bus) => {
                if let Err(error) = bus.ensure_application(spec).await {
                    warn!(%error, app = spec.label(), "application wallpaper verification failed");
                }
            }
            Err(error) => warn!(%error, "process manager unavailable"),
        }
    }

    /// Brings the photo-book surface up: ensures the endpoint
    /// answers (spawning `photo-bookd` through the process manager
    /// otherwise), then applies the spec and mirrors playback. On
    /// verify ticks only the playback state is re-synced - applied
    /// overrides and an active presentation are trusted.
    async fn activate_photo_book(&mut self, spec: PhotoBookSpec, paused: bool, verify: bool) {
        if verify && self.active.as_ref() == Some(&Desired::PhotoBook(spec.clone())) {
            match self.photo_book.sync_playback(paused).await {
                Ok(()) => return,
                // Endpoint lost (daemon restart/crash) - fall
                // through to the full activation path, which
                // re-probes reachability and respawns via the
                // process manager.
                Err(error) => {
                    debug!(%error, "photo-book playback sync failed - re-activating");
                    self.active = None;
                }
            }
        }
        if !self.photo_book.reachable().await {
            let listen = self.options.photo_book_listen();
            let spawned = match self.process_manager().await {
                Ok(bus) => bus.ensure_photo_book(&spec, &listen).await,
                Err(error) => Err(error),
            };
            if let Err(error) = spawned {
                warn!(%error, "photo-book endpoint unreachable and spawn failed");
                return;
            }
            if !self.photo_book.wait_reachable().await {
                warn!("photo-book daemon did not come up on {}", self.options.photo_book_endpoint);
                return;
            }
        }
        match self.photo_book.activate(&spec, paused).await {
            Ok(()) => self.active = Some(Desired::PhotoBook(spec)),
            Err(error) => warn!(%error, "photo-book activation failed"),
        }
    }

    /// Tears the active surface down: application wallpapers are
    /// stopped through the process manager (also clears stray
    /// records under our namespace), the photo-book daemon is
    /// suspended in place.
    async fn deactivate_all(&mut self) {
        match self.active.take() {
            None => {}
            Some(Desired::Application(spec)) => match self.process_manager().await {
                Ok(bus) => {
                    if let Err(error) = bus.stop(spec.label()).await {
                        warn!(%error, app = spec.label(), "failed to stop application wallpaper");
                    }
                }
                Err(error) => warn!(%error, "process manager unavailable"),
            },
            Some(Desired::PhotoBook(_)) => {
                if let Err(error) = self.photo_book.suspend().await {
                    debug!(%error, "photo-book suspend failed");
                }
            }
        }
    }
}
