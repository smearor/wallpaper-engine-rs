//! `PhotoBookSpec` - a `PhotoBook` wallpaper item resolved to its
//! photo-book overrides and `photo-bookd` spawn parameters.

use process_manager_model::Namespace;
use process_manager_model::StartProcessArgs;
use wallpaper_engine_model::PhotoBookFolder;
use wallpaper_engine_model::PhotoBookProfile;
use wallpaper_engine_model::SmearorLayer;

/// The binary the supervisor spawns when no photo-book daemon
/// answers its endpoint.
const PHOTO_BOOK_BINARY: &str = "photo-bookd";

/// A wallpaper item rendered by the photo-book daemon: the
/// per-item overrides plus the spawn parameters used when the
/// supervisor has to launch `photo-bookd` itself.
#[derive(Debug, Clone, PartialEq)]
pub struct PhotoBookSpec {
    /// Profile to activate (`None` keeps the daemon's pick).
    pub profile: Option<PhotoBookProfile>,
    /// Photo pool override (`None` keeps the profile's folder).
    pub image_folder: Option<PhotoBookFolder>,
    /// Layer-shell layer for the daemon's surface (`None` spawns
    /// on `bottom` - the wallpaper use-case).
    pub layer: Option<SmearorLayer>,
}

impl PhotoBookSpec {
    /// The raw (unscoped) process label - the supervisor namespaces
    /// it under `wallpaper-engine:`.
    pub fn label(&self) -> &'static str {
        "photo-book"
    }

    /// The `photo-bookd` argv for a supervisor-spawned instance:
    /// headless (suspended until `Resume`), GraphQL bound to the
    /// supervisor's endpoint and the surface on the picked layer.
    /// `listen` is the `host:port` the daemon binds.
    pub fn spawn_args(&self, listen: &str) -> Vec<String> {
        vec![
            "--headless".to_string(),
            "--graphql-listen".to_string(),
            listen.to_string(),
            "--layer".to_string(),
            layer_name(self.layer.unwrap_or(SmearorLayer::Bottom)),
        ]
    }

    /// The `start_process` payload wrapping [`Self::spawn_args`]:
    /// auto-restart on crash, die with the manager.
    pub fn start_process_args(&self, namespace: Option<Namespace>, listen: &str) -> StartProcessArgs {
        StartProcessArgs {
            namespace,
            command: PHOTO_BOOK_BINARY.to_string(),
            args: Some(self.spawn_args(listen)),
            terminate_on_exit: Some(true),
            restart_on_exit: Some(true),
            ..Default::default()
        }
    }
}

/// The lowercase CLI/GraphQL spelling of a layer pick.
pub(crate) fn layer_name(layer: SmearorLayer) -> String {
    format!("{layer:?}").to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_args_heads_off_with_the_picked_layer() {
        let spec = PhotoBookSpec {
            profile: None,
            image_folder: None,
            layer: Some(SmearorLayer::Background),
        };
        assert_eq!(
            spec.spawn_args("127.0.0.1:7380"),
            vec!["--headless", "--graphql-listen", "127.0.0.1:7380", "--layer", "background"]
        );
    }

    #[test]
    fn spawn_args_defaults_to_bottom() {
        let spec = PhotoBookSpec {
            profile: None,
            image_folder: None,
            layer: None,
        };
        assert!(spec.spawn_args("127.0.0.1:7380").ends_with(&["bottom".to_string()]));
    }
}
