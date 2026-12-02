//! `serve`/`spawn` - runs the D-Bus service on the session bus and
//! forwards domain events as signals until the runtime stops.

use crate::service::WallpaperService;
use crate::signals::emit_signal;
use std::future::pending;
use std::thread::JoinHandle;
use tokio::runtime::Runtime;
use tokio::sync::broadcast::error::RecvError;
use tracing::error;
use tracing::info;
use tracing::warn;
use wallpaper_engine_runtime::WallpaperHandle;
use zbus::connection;
use zbus::object_server::SignalEmitter;

/// Well-known bus name of the wallpaper daemon's D-Bus service.
pub const BUS_NAME: &str = "io.smearor.WallPaperEngine";

/// Object path of the engine service.
pub const OBJECT_PATH: &str = "/io/smearor/WallPaperEngine";

/// Serves `io.smearor.WallPaperEngine1` on the session bus and
/// forwards domain events as signals until the runtime's event
/// stream closes.
pub async fn serve(handle: WallpaperHandle) -> zbus::Result<()> {
    let connection = connection::Builder::session()?
        .name(BUS_NAME)?
        .serve_at(OBJECT_PATH, WallpaperService::new(handle.clone()))?
        .build()
        .await?;
    info!(bus = BUS_NAME, path = OBJECT_PATH, "D-Bus service listening");
    serve_on_connection(&connection, handle).await
}

/// The signal-forwarding loop behind [`serve`], split out so tests
/// can drive it on a private bus connection.
pub async fn serve_on_connection(connection: &zbus::Connection, handle: WallpaperHandle) -> zbus::Result<()> {
    let emitter = SignalEmitter::new(connection, OBJECT_PATH)?;
    let mut events = handle.subscribe();
    loop {
        match events.recv().await {
            Ok(event) => {
                if let Err(error) = emit_signal(&emitter, &event).await {
                    warn!(%error, ?event, "failed to emit D-Bus signal");
                }
            }
            Err(RecvError::Lagged(skipped)) => warn!(skipped, "D-Bus signal forwarder lagged"),
            Err(RecvError::Closed) => {
                info!("event stream closed, stopping D-Bus signals");
                break;
            }
        }
    }

    // Keep the connection alive even after the event stream ends so
    // methods stay callable.
    pending::<()>().await;
    Ok(())
}

/// Spawns the D-Bus service on a dedicated thread with its own tokio
/// runtime, keeping the daemon's GTK mainloop and engine task
/// untouched.
pub fn spawn(handle: WallpaperHandle) -> JoinHandle<()> {
    std::thread::spawn(move || match Runtime::new() {
        Ok(runtime) => {
            if let Err(error) = runtime.block_on(serve(handle)) {
                error!(%error, "D-Bus service failed");
            }
        }
        Err(error) => error!(%error, "failed to start D-Bus runtime"),
    })
}
