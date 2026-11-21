use crate::PlaylistId;
use crate::RotationName;
use serde::Deserialize;
use serde::Serialize;

/// What a scene plays: a fixed playlist or a playlist rotation.
///
/// TOML shape: `content = { playlist = "nature" }` or
/// `content = { rotation = "daycycle" }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum SceneContent {
    /// A single playlist, played until the scene changes.
    Playlist(PlaylistId),
    /// A named playlist rotation.
    Rotation(RotationName),
}
