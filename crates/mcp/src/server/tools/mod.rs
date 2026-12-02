//! Topic tool modules - each contributes a named `#[tool_router]`
//! merged into the server-wide router in `handler.rs`.

pub(crate) mod engine;
pub(crate) mod playback;
pub(crate) mod playlists;
pub(crate) mod scenes;
