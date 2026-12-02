//! `WallpaperMcp` - the MCP server type bridging the
//! [`WallpaperHandle`] to tools and resources. The tool impls live
//! in `crate::server::tools` topic modules; each contributes a
//! named `#[tool_router]` merged in `handler.rs`.

use wallpaper_engine_runtime::WallpaperHandle;

/// MCP server bridging the [`WallpaperHandle`] to tools and
/// resources.
#[derive(Clone)]
pub struct WallpaperMcp {
    /// Runtime handle shared by all topic tool impls.
    pub(crate) handle: WallpaperHandle,
}

impl WallpaperMcp {
    /// Creates the MCP server for the given runtime handle.
    pub fn new(handle: WallpaperHandle) -> Self {
        Self { handle }
    }
}
