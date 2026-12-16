//! `AppsError` - the failure surface of the external-surface
//! supervisor: transport, daemon call and decode errors.

/// Errors raised by the supervisor's process-manager and photo-book
/// interactions. All variants are recoverable: the reconcile loop
/// logs them and retries on the next tick or snapshot change.
#[derive(Debug, thiserror::Error)]
pub enum AppsError {
    /// Session-bus transport or connection failure.
    #[error("process-manager D-Bus transport: {0}")]
    ProcessManagerTransport(#[from] zbus::Error),
    /// The process-manager daemon answered with an fdo error
    /// (unknown label, spawn rejected, ...).
    #[error("process-manager call failed: {0}")]
    ProcessManagerCall(#[from] zbus::fdo::Error),
    /// The photo-book GraphQL client failed (connectivity,
    /// decode, remote error).
    #[error("photo-book client: {0}")]
    PhotoBook(#[from] photo_book_client::ClientError),
    /// A daemon-provided JSON payload could not be decoded.
    #[error("daemon payload decode: {0}")]
    Decode(#[from] serde_json::Error),
    /// `ProcessManagerBus::connect` raced and lost - kept for the
    /// panic-free accessor, never constructed in practice.
    #[error("process-manager bus not connected")]
    BusNotConnected,
}
