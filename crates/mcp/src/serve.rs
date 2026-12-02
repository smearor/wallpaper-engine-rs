//! `serve_stdio`, `serve_http` and `spawn_http` - the MCP
//! transports.

use crate::server::WallpaperMcp;
use axum::Router;
use rmcp::ServiceExt;
use rmcp::transport::stdio;
use rmcp::transport::streamable_http_server::StreamableHttpServerConfig;
use rmcp::transport::streamable_http_server::StreamableHttpService;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use tracing::error;
use tracing::info;
use wallpaper_engine_runtime::WallpaperHandle;

/// Serves MCP on stdin/stdout until the client disconnects.
///
/// Only usable when the daemon does not write other output to
/// stdout.
pub async fn serve_stdio(handle: WallpaperHandle) -> io::Result<()> {
    let service = WallpaperMcp::new(handle).serve(stdio()).await.map_err(io::Error::other)?;
    service.waiting().await.map_err(io::Error::other)?;
    Ok(())
}

/// Serves the MCP streamable-HTTP endpoint on `/mcp`.
pub async fn serve_http(handle: WallpaperHandle, addr: SocketAddr) -> io::Result<()> {
    // The default host allowlist is localhost-only - LAN deployments
    // must allow their own bound address (both `host` and
    // `host:port` forms, the check normalizes against the
    // authority).
    let allowed_hosts = [
        "localhost".to_string(),
        "127.0.0.1".to_string(),
        "::1".to_string(),
        addr.ip().to_string(),
        addr.to_string(),
    ];
    let service = StreamableHttpService::new(
        move || Ok(WallpaperMcp::new(handle.clone())),
        Arc::new(LocalSessionManager::default()),
        StreamableHttpServerConfig::default().with_allowed_hosts(allowed_hosts),
    );
    let app = Router::new().route_service("/mcp", service);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    info!(%addr, "MCP endpoint listening");
    axum::serve(listener, app).await
}

/// Spawns the MCP HTTP endpoint on a dedicated thread with its own
/// tokio runtime, keeping the daemon's GTK mainloop and engine task
/// untouched.
pub fn spawn_http(handle: WallpaperHandle, addr: SocketAddr) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || match tokio::runtime::Runtime::new() {
        Ok(runtime) => {
            if let Err(error) = runtime.block_on(serve_http(handle, addr)) {
                error!(%error, "MCP server failed");
            }
        }
        Err(error) => error!(%error, "failed to start MCP runtime"),
    })
}
