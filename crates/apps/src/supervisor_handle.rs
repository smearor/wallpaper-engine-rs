//! `SupervisorHandle` - the shutdown handle of the spawned
//! supervisor task.

use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tracing::warn;

/// Handle of the spawned supervisor: [`shutdown`](Self::shutdown)
/// signals the loop and awaits its teardown (the active external
/// surface is stopped/suspended first).
pub struct SupervisorHandle {
    /// The stop signal end.
    shutdown: Option<oneshot::Sender<()>>,
    /// The supervisor's Tokio task.
    task: JoinHandle<()>,
}

impl SupervisorHandle {
    /// Wraps the channel end and task.
    pub(crate) fn new(shutdown: oneshot::Sender<()>, task: JoinHandle<()>) -> Self {
        Self {
            shutdown: Some(shutdown),
            task,
        }
    }

    /// Signals the supervisor loop to stop and waits for its
    /// teardown to complete.
    pub async fn shutdown(mut self) {
        if let Some(shutdown) = self.shutdown.take()
            && shutdown.send(()).is_err()
        {
            warn!("supervisor already gone - skipping shutdown signal");
        }
        if let Err(error) = self.task.await {
            warn!(%error, "supervisor task join failed");
        }
    }
}
