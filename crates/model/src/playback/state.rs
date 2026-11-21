use serde::Deserialize;
use serde::Serialize;

/// Playback state of the active item.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "zbus", derive(zvariant::Type))]
#[serde(rename_all = "lowercase")]
pub enum PlaybackState {
    /// The active item is playing/ticking.
    #[default]
    Playing,
    /// Playback is paused; elapsed time is frozen.
    Paused,
    /// Playback stopped; `Play` restarts at the first item.
    Stopped,
    /// The renderer is still loading the item (video open, image
    /// decode) - reported back by the renderer, not engine-set.
    Loading,
    /// The item failed to load; the engine advances or stays
    /// depending on the retry policy of the renderer.
    Error,
}
