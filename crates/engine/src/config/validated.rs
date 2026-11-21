use crate::config::interaction::InteractionConfig;
use smearor_commons_layer::LayerConfig;
use std::path::PathBuf;
use wallpaper_engine_model::Playlist;
use wallpaper_engine_model::PlaylistRotation;
use wallpaper_engine_model::Scene;
use wallpaper_engine_model::SceneId;

/// Validated, domain-ready engine configuration.
///
/// Produced by [`crate::config::ConfigFile::into_config`] from the
/// raw TOML document - all cross-references are resolved and
/// invariants checked at that point.
#[derive(Debug, Clone)]
pub struct Config {
    /// Path the configuration was loaded from; `SaveConfig` and
    /// `Reload` need it - `None` for in-memory configs.
    pub source_path: Option<PathBuf>,
    /// The scene active at engine start.
    pub active_scene: SceneId,
    /// Global layer-shell configuration (per-scene `layer` fields
    /// override individual values).
    pub layer: LayerConfig,
    /// Interaction adapter configuration (Phase 6).
    pub interaction: InteractionConfig,
    /// All configured playlists.
    pub playlists: Vec<Playlist>,
    /// All configured playlist rotations.
    pub rotations: Vec<PlaylistRotation>,
    /// All configured scenes.
    pub scenes: Vec<Scene>,
}
