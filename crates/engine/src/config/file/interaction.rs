use serde::Deserialize;
use serde::Serialize;

/// `[interaction]` section of the config file.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct InteractionConfigFile {
    /// Whether the tangible-objects adapter runs at all.
    #[serde(default = "default_interaction_enabled")]
    pub enabled: bool,
    /// GraphQL endpoint of the tangible-objects daemon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<String>,
}

fn default_interaction_enabled() -> bool {
    true
}
