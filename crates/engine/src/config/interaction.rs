/// `[interaction]` section: subscription to `tangible-objects`.
#[derive(Debug, Clone)]
pub struct InteractionConfig {
    /// Whether the adapter subscribes at all.
    pub enabled: bool,
    /// GraphQL endpoint of the `tangible-objects` daemon.
    pub endpoint: Option<String>,
}
