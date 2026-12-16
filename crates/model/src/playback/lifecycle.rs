use serde::Deserialize;
use serde::Serialize;
use smearor_commons_i18n::HasL10nKey;

/// Engine lifecycle: running or fully suspended.
///
/// `Suspended` stops ticks, decoding and rendering and tears down
/// the layer-shell surface while the daemon and its interfaces stay
/// alive (resource saving under load, distraction-free work);
/// `wallpaperd --headless` starts in this state. `Resume` rebuilds
/// the surface and continues playback.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "zbus", derive(zvariant::Type))]
#[serde(rename_all = "lowercase")]
pub enum LifecycleState {
    /// Engine ticks, renders and decodes.
    #[default]
    Running,
    /// Everything frozen; surface destroyed, daemon waits for
    /// `WallpaperCommand::Resume`.
    Suspended,
}

impl HasL10nKey for LifecycleState {
    fn l10n_key(&self) -> &str {
        match self {
            Self::Running => "lifecycle-running",
            Self::Suspended => "lifecycle-suspended",
        }
    }
}
