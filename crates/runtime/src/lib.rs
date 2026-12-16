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
//! The channel plumbing is the generic
//! [`smearor_commons_daemon::RuntimeHub`]/[`RuntimeHandle`](smearor_commons_daemon::RuntimeHandle)
//! pattern (`tokio` feature); the command channel carries
//! [`WallpaperEnvelope`]s so a command's ack correlates its
//! confirmation. [`WallpaperHandle`] stays a wrapper struct - it adds
//! the renderer end-signal channel on top of the shared handle.
//! [`Confirmed`]/[`DispatchError`] are domain aliases of the shared
//! generic types.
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

mod wallpaper_handle;
mod wallpaper_runtime;

pub use smearor_commons_daemon::CommandEnvelope;
use wallpaper_engine_engine::EngineError;
use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_model::WallpaperCommand;
use wallpaper_engine_model::WallpaperSnapshot;
pub use wallpaper_handle::WallpaperHandle;
pub use wallpaper_runtime::COMMAND_CHANNEL_CAPACITY;
pub use wallpaper_runtime::EVENT_CHANNEL_CAPACITY;
pub use wallpaper_runtime::WallpaperRuntime;

/// The unit the command channel carries: a `WallpaperCommand` plus
/// its one-shot acknowledgement, resolved by the runtime right after
/// applying and publishing (`Ok(())` on acceptance,
/// `Err(EngineError)` on rejection).
pub type WallpaperEnvelope = CommandEnvelope<WallpaperCommand, Result<(), EngineError>>;

/// Result of [`WallpaperHandle::send_confirmed`]: the first event
/// matching the caller's predicate - `None` when the command applied
/// without emitting (e.g. a no-op `SetRotation`, an unchanged
/// `SetOrientation`) - plus the post-application snapshot.
pub type Confirmed = smearor_commons_daemon::Confirmed<Option<DomainEvent>, WallpaperSnapshot>;

/// Failure of [`WallpaperHandle::send_confirmed`].
pub type DispatchError = smearor_commons_daemon::DispatchError<EngineError>;
