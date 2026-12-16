//! `wallpaper-engine-apps`: the external-surface supervisor.
//!
//! Wallpaper items whose source renders outside the daemon's own
//! GTK surface - `Application` items and `PhotoBook` items - are
//! reconciled here: the [`ApplicationSupervisor`] watches the engine
//! snapshot and keeps the desired external surface up.
//!
//! - `Application` items are spawned, monitored and stopped through
//!   the shared `process-managerd` session-bus interface
//!   (`io.smearor.ProcessManager1`) under the `wallpaper-engine:`
//!   label namespace; a desktop-entry start falls back to a plain
//!   process spawn when the reference resolves to no `.desktop`
//!   file.
//! - `PhotoBook` items talk to a `photo-bookd` instance over its
//!   GraphQL endpoint. When the endpoint does not answer, the
//!   supervisor spawns `photo-bookd --headless` through the process
//!   manager; per-item overrides (profile, image folder, layer) are
//!   applied via the client and engine lifecycle/playback are
//!   mirrored as suspend/resume and pause/play.

mod application_spec;
mod desired;
mod error;
mod monitor_event;
mod photo_book;
mod photo_book_spec;
mod process_manager;
mod supervisor;
mod supervisor_handle;
mod supervisor_options;

pub use application_spec::ApplicationSpec;
pub use desired::Desired;
pub use error::AppsError;
pub use photo_book_client::Endpoint;
pub use photo_book_spec::PhotoBookSpec;
pub use supervisor::ApplicationSupervisor;
pub use supervisor_handle::SupervisorHandle;
pub use supervisor_options::SupervisorOptions;
