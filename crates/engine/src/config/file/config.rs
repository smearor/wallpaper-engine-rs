use crate::config::file::interaction::InteractionConfigFile;
use crate::config::file::playlist::PlaylistFile;
use crate::config::file::rotation::RotationFile;
use crate::config::file::scene::SceneFile;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_layer::LayerConfig;

/// Raw `config.toml` document (serde shape, pre-validation).
///
/// Field names mirror the TOML keys; conversion into validated
/// domain types happens in `validate.rs`. Also serializable - the
/// `SaveConfig` command writes the engine state back through this
/// shape.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ConfigFile {
    /// Scene active at engine start (required for `Config`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_scene: Option<String>,
    /// Global `[layer]` section.
    #[serde(default)]
    pub layer: LayerConfigFile,
    /// `[interaction]` section (Phase-6 adapter).
    #[serde(default)]
    pub interaction: InteractionConfigFile,
    /// All `[[playlists]]` tables.
    #[serde(default)]
    pub playlists: Vec<PlaylistFile>,
    /// All `[[rotations]]` tables.
    #[serde(default)]
    pub rotations: Vec<RotationFile>,
    /// All `[[scenes]]` tables.
    #[serde(default)]
    pub scenes: Vec<SceneFile>,
}

/// `[layer]` section: layer-shell surface defaults.
///
/// A thin serde wrapper around `LayerConfig` so the TOML shape can
/// differ from the domain type where needed.
pub type LayerConfigFile = LayerConfig;
