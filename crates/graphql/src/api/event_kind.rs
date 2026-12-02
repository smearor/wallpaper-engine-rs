/// Kind of a [`DomainEvent`](wallpaper_engine_model::DomainEvent) on
/// the wire.
///
/// `Lagged` is not a domain event - it marks a broadcast gap a slow
/// subscription skipped over, so consumers see the loss instead of a
/// silent hole in the stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, async_graphql::Enum)]
pub enum EventKind {
    /// The active wallpaper item changed.
    WallpaperChanged,
    /// The active playlist changed (manually or via rotation).
    PlaylistChanged,
    /// The active scene changed.
    SceneChanged,
    /// The playback state changed.
    PlaybackChanged,
    /// The content orientation changed.
    OrientationChanged,
    /// Surface visibility changed.
    VisibilityChanged,
    /// The lifecycle changed (suspend/resume).
    LifecycleChanged,
    /// The playback volume changed.
    VolumeChanged,
    /// The image fit mode changed.
    FitModeChanged,
    /// The item transition kind changed.
    TransitionChanged,
    /// Effect parameters changed.
    EffectParamsChanged,
    /// An interaction was dispatched to the effects.
    InteractionDispatched,
    /// A playlist was created or updated.
    PlaylistDefined,
    /// A playlist was removed.
    PlaylistRemoved,
    /// A scene was created or updated.
    SceneDefined,
    /// A scene was removed.
    SceneRemoved,
    /// The configuration was persisted to disk.
    ConfigSaved,
    /// The configuration was reloaded from disk.
    ConfigReloaded,
    /// The subscription lagged behind the broadcast channel;
    /// `skipped` counts the dropped events.
    Lagged,
}
