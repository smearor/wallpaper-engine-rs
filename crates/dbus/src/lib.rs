//! D-Bus interface of the wallpaper engine daemon.
//!
//! Exposes the [`WallpaperRuntime`](wallpaper_engine_runtime) state
//! on the session bus: `io.smearor.WallPaperEngine` serves
//! `io.smearor.WallPaperEngine1` at `/io/smearor/WallPaperEngine`
//! with one method per `WallpaperCommand`, read properties for the
//! snapshot scalars and one signal per `DomainEvent` kind.
//!
//! Wire conventions match memo: seats travel as `(s d)` tuples
//! (anchor spelling + perimeter offset, `NaN` = unpinned), enum-ish
//! arguments as lowercase serde strings, complex payloads as `a{sv}`
//! dictionaries.
//!
//! [`serve`] runs the service; [`spawn`] runs it on a dedicated
//! thread with its own tokio runtime so the GTK mainloop and the
//! engine task stay untouched.

mod error;
mod iface;
mod serve;
mod service;
mod signals;
mod wire;

pub use serve::BUS_NAME;
pub use serve::OBJECT_PATH;
pub use serve::serve;
pub use serve::serve_on_connection;
pub use serve::spawn;
pub use service::WallpaperService;
