//! `WallpaperMcp` - the MCP server bridging the
//! [`WallpaperHandle`] to tools and resources. The tool impls live
//! in `tools` topic modules; each contributes a named
//! `#[tool_router]` merged in `tool_router`.

mod handler;
mod helpers;
pub(crate) mod tools;
mod wallpaper_mcp;

pub use wallpaper_mcp::WallpaperMcp;
