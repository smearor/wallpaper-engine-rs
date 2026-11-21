use std::time::Duration;
use thiserror::Error;

/// Failure of [`crate::WallpaperHandle::send_confirmed`].
#[derive(Debug, Error)]
pub enum DispatchError {
    /// The command channel is closed - the runtime task has ended.
    #[error("command channel closed")]
    ChannelClosed,
    /// The event broadcast ended before a confirming event arrived.
    #[error("event channel closed before confirmation")]
    EventClosed,
    /// No confirming event arrived within the timeout.
    #[error("no confirming event within {0:?}")]
    Timeout(Duration),
}
