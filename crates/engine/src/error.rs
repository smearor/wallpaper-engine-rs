use thiserror::Error;
use wallpaper_engine_model::ModelError;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::RotationName;
use wallpaper_engine_model::SceneId;
use wallpaper_engine_model::WallpaperId;

/// Errors returned by command application, config loading and
/// validation.
///
/// A rejected command emits no `DomainEvent` - callers of
/// `Engine::apply` get the error, subscribers see nothing.
#[derive(Debug, Error)]
pub enum EngineError {
    /// The configuration file could not be read or written.
    #[error("config I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// The configuration file is not valid TOML.
    #[error("invalid TOML: {0}")]
    Parse(#[from] toml::de::Error),
    /// The configuration could not be serialized back to TOML.
    #[error("TOML serialization failed: {0}")]
    Serialize(#[from] toml::ser::Error),
    /// A domain type rejected its input.
    #[error("invalid domain value: {0}")]
    Model(#[from] ModelError),
    /// A JSON conversion failed (effect params, serialization).
    #[error("JSON conversion failed: {0}")]
    Json(#[from] serde_json::Error),
    /// Two playlists share a name.
    #[error("duplicate playlist name: {0}")]
    DuplicatePlaylistName(String),
    /// Two rotations share a name.
    #[error("duplicate rotation name: {0}")]
    DuplicateRotationName(String),
    /// Two scenes share a name.
    #[error("duplicate scene name: {0}")]
    DuplicateSceneName(String),
    /// Two items in one playlist share an id.
    #[error("duplicate item id `{id}` in playlist `{playlist}`")]
    DuplicateItemId {
        /// The playlist containing the duplicates.
        playlist: String,
        /// The duplicated item id.
        id: String,
    },
    /// A playlist has no items.
    #[error("playlist is empty: {0}")]
    EmptyPlaylist(String),
    /// A rotation has no entries.
    #[error("rotation is empty: {0}")]
    EmptyRotation(String),
    /// An item declares not exactly one source, or carries
    /// `params` without an `effect` source.
    #[error("invalid item at index {index} in playlist `{playlist}`: exactly one of image/video/effect/application/menu required; params only with effect")]
    InvalidItemSource {
        /// The playlist containing the item.
        playlist: String,
        /// The item index.
        index: usize,
    },
    /// An item's source is incompatible with the playlist kind.
    #[error("item at index {index} in playlist `{playlist}` does not fit kind `{kind}`")]
    IncompatibleItem {
        /// The playlist containing the item.
        playlist: String,
        /// The item index.
        index: usize,
        /// The playlist kind that rejected the item.
        kind: String,
    },
    /// A scene declares both or neither of playlist/rotation.
    #[error("scene `{scene}` needs exactly one of content.playlist or content.rotation")]
    InvalidSceneContent {
        /// The scene with the invalid content.
        scene: String,
    },
    /// A scene declares both or neither of seat/degrees.
    #[error("scene `{scene}` needs exactly one of orientation.seat or orientation.degrees")]
    InvalidOrientation {
        /// The scene with the invalid orientation.
        scene: String,
    },
    /// A seat name is not a table side or cardinal direction.
    #[error("unknown seat name `{seat}` in scene `{scene}` (use south/north/east/west or bottom/top/left/right)")]
    UnknownSeatName {
        /// The scene with the unknown seat.
        scene: String,
        /// The rejected seat name.
        seat: String,
    },
    /// The referenced playlist does not exist.
    #[error("playlist not found: {0}")]
    PlaylistNotFound(PlaylistId),
    /// The referenced scene does not exist.
    #[error("scene not found: {0}")]
    SceneNotFound(SceneId),
    /// The referenced rotation does not exist.
    #[error("rotation not found: {0}")]
    RotationNotFound(RotationName),
    /// The referenced item does not exist in the active playlist.
    #[error("wallpaper item not found: {0}")]
    WallpaperNotFound(WallpaperId),
    /// The active scene cannot be removed.
    #[error("cannot remove the active scene: {0}")]
    SceneIsActive(SceneId),
    /// The playlist is still referenced by a scene or rotation.
    #[error("playlist `{0}` is still referenced by a scene or rotation")]
    PlaylistInUse(PlaylistId),
    /// `SaveConfig`/`Reload` needs a config path; the engine was
    /// built from an in-memory config.
    #[error("no config file path - engine was built from an in-memory config")]
    NoConfigPath,
}
