//! `ProcessManagerBus` - the supervisor's facade over the shared
//! `io.smearor.ProcessManager1` session-bus interface.

use crate::ApplicationSpec;
use crate::AppsError;
use crate::PhotoBookSpec;
use crate::monitor_event::MonitorEvent;
use futures_util::StreamExt;
use process_manager_model::Label;
use process_manager_model::Namespace;
use process_manager_model::ProcessInfo;
use process_manager_model::dbus::ProcessManagerProxy;
use tokio::sync::mpsc;
use tracing::debug;
use tracing::error;
use tracing::warn;

/// The label namespace isolating this consumer's process group
/// inside the shared daemon.
const NAMESPACE: &str = "wallpaper-engine";

/// The label prefix every scoped process record carries -
/// `"wallpaper-engine:<label>"`.
const LABEL_PREFIX: &str = "wallpaper-engine:";

/// Thin async wrapper around the process-manager proxy - owns the
/// session-bus connection, scopes labels under the consumer
/// namespace and forwards exit-class signals.
pub(crate) struct ProcessManagerBus {
    /// The typed `io.smearor.ProcessManager1` stub.
    proxy: ProcessManagerProxy<'static>,
    /// The consumer namespace labels are scoped under (`None` when
    /// the literal ever fails validation - labels stay unscoped).
    namespace: Option<Namespace>,
}

impl ProcessManagerBus {
    /// Connects to the session bus and builds the proxy.
    pub async fn connect() -> Result<Self, AppsError> {
        let connection = zbus::Connection::session().await?;
        let proxy = ProcessManagerProxy::new(&connection).await?;
        Ok(Self {
            proxy,
            namespace: Namespace::new(NAMESPACE).ok(),
        })
    }

    /// The scoped label `wallpaper-engine:<label>`.
    pub(crate) fn scoped_label(&self, label: impl AsRef<str>) -> Label {
        Label::scoped(self.namespace.as_ref(), label)
    }

    /// Subscribes the exit-class signals and forwards matching
    /// events for this namespace into `sender`. Best-effort: a
    /// failed subscription logs and is retried on reconnect.
    pub async fn forward_signals(&self, sender: mpsc::Sender<MonitorEvent>) {
        macro_rules! forward {
            ($receive:ident, $variant:ident) => {{
                let proxy = self.proxy.clone();
                let sender = sender.clone();
                tokio::spawn(async move {
                    match proxy.$receive().await {
                        Ok(mut stream) => {
                            while let Some(signal) = stream.next().await {
                                match signal.args() {
                                    Ok(args) => {
                                        if args.data().label.as_str().starts_with(LABEL_PREFIX) {
                                            debug!(label = %args.data().label, "process-manager exit signal");
                                            if sender.send(MonitorEvent::$variant(args.data().clone())).await.is_err() {
                                                break;
                                            }
                                        }
                                    }
                                    Err(error) => warn!(%error, "failed to decode process-manager signal"),
                                }
                            }
                        }
                        Err(error) => error!(%error, "process-manager signal subscription failed"),
                    }
                });
            }};
        }
        forward!(receive_process_stopped, Stopped);
        forward!(receive_process_crashed, Crashed);
        forward!(receive_process_failed, Failed);
    }

    /// Every process record under this consumer's namespace.
    async fn processes(&self) -> Result<Vec<ProcessInfo>, AppsError> {
        let json = self.proxy.list_processes().await?;
        let all: Vec<ProcessInfo> = serde_json::from_str(&json)?;
        Ok(all.into_iter().filter(|info| info.label.as_str().starts_with(LABEL_PREFIX)).collect())
    }

    /// Whether a live record exists under the scoped `label`
    /// (`Starting`, `Running`, `Stopping`, `Restarting`, `Waiting`).
    async fn alive(&self, label: &Label) -> Result<bool, AppsError> {
        Ok(self.processes().await?.iter().any(|info| &info.label == label && info.state.is_alive()))
    }

    /// Ensures an `Application` item runs under the process
    /// manager: a live record short-circuits, stale records are
    /// cleared, then `start_application` resolves the desktop entry
    /// with a plain `start_process` spawn as fallback.
    pub async fn ensure_application(&self, spec: &ApplicationSpec) -> Result<(), AppsError> {
        let label = self.scoped_label(spec.label());
        if self.alive(&label).await? {
            return Ok(());
        }
        // Clear stale (Stopped/Crashed/Failed) records for the label.
        self.proxy.stop_label(label.clone()).await?;
        let config_json = serde_json::to_string(&spec.start_application_args(self.namespace.clone()))?;
        match self.proxy.start_application(label.clone(), spec.label(), &config_json).await {
            Ok(id) => {
                debug!(app = spec.label(), %id, "application wallpaper spawned via desktop entry");
                return Ok(());
            }
            Err(error) => {
                debug!(app = spec.label(), %error, "desktop entry lookup failed - falling back to plain spawn");
            }
        }
        let config_json = serde_json::to_string(&spec.start_process_args(self.namespace.clone()))?;
        let _ = self.proxy.start_process(label, &config_json).await?;
        Ok(())
    }

    /// Ensures the photo-book daemon runs under the process
    /// manager (used when its GraphQL endpoint does not answer).
    pub async fn ensure_photo_book(&self, spec: &PhotoBookSpec, listen: &str) -> Result<(), AppsError> {
        let label = self.scoped_label(spec.label());
        if self.alive(&label).await? {
            return Ok(());
        }
        self.proxy.stop_label(label.clone()).await?;
        let config_json = serde_json::to_string(&spec.start_process_args(self.namespace.clone(), listen))?;
        let _ = self.proxy.start_process(label, &config_json).await?;
        debug!("photo-book daemon spawned via process manager");
        Ok(())
    }

    /// Stops every process under the scoped `label`.
    pub async fn stop(&self, label: impl AsRef<str>) -> Result<(), AppsError> {
        self.proxy.stop_label(self.scoped_label(label)).await?;
        Ok(())
    }

    /// Stops all live wallpaper-engine scoped processes whose label
    /// is not in `keep` - sweeps stray records left over by earlier
    /// daemon runs or a crashed supervisee.
    pub async fn stop_except(&self, keep: &[Label]) -> Result<(), AppsError> {
        for info in self.processes().await? {
            if !keep.contains(&info.label) && info.state.is_alive() {
                debug!(label = %info.label, "stopping stray supervised process");
                self.proxy.stop_label(info.label.clone()).await?;
            }
        }
        Ok(())
    }
}
