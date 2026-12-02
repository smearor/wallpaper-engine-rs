use tokio::sync::oneshot;
use wallpaper_engine_engine::EngineError;
use wallpaper_engine_model::WallpaperCommand;

/// A command plus its one-shot acknowledgement - the unit the
/// command channel carries so `send_confirmed` can correlate a
/// confirmation to *its* command rather than any snapshot flip.
///
/// The runtime resolves `ack` right after applying and publishing:
/// `Ok(())` on acceptance, `Err(EngineError)` on rejection.
pub(crate) struct CommandEnvelope {
    /// The command to apply.
    pub command: WallpaperCommand,
    /// Resolves once the command has been applied (or rejected).
    pub ack: oneshot::Sender<Result<(), EngineError>>,
}

impl CommandEnvelope {
    /// Wraps `command` and returns the receiving half of the ack.
    pub fn new(command: WallpaperCommand) -> (Self, oneshot::Receiver<Result<(), EngineError>>) {
        let (ack, ack_rx) = oneshot::channel();
        (Self { command, ack }, ack_rx)
    }
}
