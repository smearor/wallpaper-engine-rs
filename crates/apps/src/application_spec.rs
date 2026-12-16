//! `ApplicationSpec` - an `Application` wallpaper item resolved to
//! its process-manager spawn parameters.

use process_manager_model::Namespace;
use process_manager_model::StartApplicationArgs;
use process_manager_model::StartProcessArgs;
use wallpaper_engine_model::ApplicationRef;

/// A wallpaper item backed by an external application: the desktop
/// reference plus the item's extra spawn arguments, managed through
/// the process-manager daemon.
#[derive(Debug, Clone, PartialEq)]
pub struct ApplicationSpec {
    /// Desktop-file id, `.desktop` path or executable name.
    pub app: ApplicationRef,
    /// Extra arguments appended to the entry's own argv.
    pub args: Vec<String>,
}

impl ApplicationSpec {
    /// The raw (unscoped) process label - the supervisor namespaces
    /// it under `wallpaper-engine:`.
    pub fn label(&self) -> &str {
        self.app.as_str()
    }

    /// The `start_application` payload: the entry resolves the
    /// command, `args` are appended, restarts and ownership are
    /// pinned so the wallpaper survives crashes and dies with the
    /// manager.
    pub fn start_application_args(&self, namespace: Option<Namespace>) -> StartApplicationArgs {
        StartApplicationArgs {
            namespace,
            args: (!self.args.is_empty()).then(|| self.args.clone()),
            terminate_on_exit: Some(true),
            restart_on_exit: Some(true),
            ..Default::default()
        }
    }

    /// The `start_process` fallback payload used when the reference
    /// resolves to no desktop entry - the reference is spawned as a
    /// plain command.
    pub fn start_process_args(&self, namespace: Option<Namespace>) -> StartProcessArgs {
        StartProcessArgs {
            namespace,
            command: self.app.as_str().to_string(),
            args: (!self.args.is_empty()).then(|| self.args.clone()),
            terminate_on_exit: Some(true),
            restart_on_exit: Some(true),
            ..Default::default()
        }
    }
}
