//! `MonitorEvent` - process-manager lifecycle signals forwarded
//! into the supervisor loop.

use process_manager_model::ProcessEventData;

/// An exit-class signal the process manager emitted for a
/// supervised label. Signals for foreign labels are filtered at
/// subscription time; the supervisor only sees its own namespace.
#[derive(Debug)]
pub(crate) enum MonitorEvent {
    /// The process exited cleanly (or was stopped).
    Stopped(ProcessEventData),
    /// The process exited non-zero or by signal.
    Crashed(ProcessEventData),
    /// Spawn or restart attempts were exhausted.
    Failed(ProcessEventData),
}
