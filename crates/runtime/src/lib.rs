//! # wallpaper-engine-runtime
//!
//! The single command path of the `wallpaper-engine` daemon.
//!
//! [`WallpaperRuntime`] owns the [`wallpaper_engine_engine::Engine`]
//! task; every mutation - GUI gesture, interface mutation, renderer
//! end signal - enters as a [`wallpaper_engine_model::WallpaperCommand`]
//! on the same channel and produces
//! [`wallpaper_engine_model::DomainEvent`]s (broadcast) plus
//! [`wallpaper_engine_model::WallpaperSnapshot`]s (watch). Interface
//! parity is guaranteed by construction.
//!
//! The runtime is also the engine's clock: after every applied
//! command it asks the engine for the next due `Instant` (item
//! duration, rotation countdown) and arms a `sleep_until` select arm
//! - no polling. `Suspended` freezes the clock: no deadline is armed,
//!   state commands still apply.
//!
//! ```text
//! WallpaperCommand ──► commands (mpsc) ──► Engine::apply
//!                                            │
//!                     ┌──────────────────────┤
//!                     ▼                      ▼
//!             events (broadcast)     snapshot (watch)
//! ```

mod command_envelope;
mod confirmed;
mod dispatch_error;
mod wallpaper_handle;
mod wallpaper_runtime;

pub use confirmed::Confirmed;
pub use dispatch_error::DispatchError;
pub use wallpaper_handle::WallpaperHandle;
pub use wallpaper_runtime::COMMAND_CHANNEL_CAPACITY;
pub use wallpaper_runtime::EVENT_CHANNEL_CAPACITY;
pub use wallpaper_runtime::WallpaperRuntime;
