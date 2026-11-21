use smearor_commons_layer::LayerConfig;
use wallpaper_engine_model::SceneOrientation;
use wallpaper_engine_model::WallpaperId;

/// The snapshot fields already reflected on the surface.
///
/// `apply_snapshot` diffs against this so unchanged fields do not
/// re-trigger GTK work; `None` marks "never applied" (fresh surface
/// or after teardown).
#[derive(Debug, Default)]
pub struct AppliedState {
    /// The currently displayed wallpaper item id.
    pub wallpaper: Option<WallpaperId>,
    /// The orientation the rotation host currently shows.
    pub orientation: Option<SceneOrientation>,
    /// The layer-shell configuration the surface was built with.
    pub layer: Option<LayerConfig>,
}
