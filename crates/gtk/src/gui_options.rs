use smearor_commons_layer::LayerConfig;

/// Startup options for the GTK wallpaper surface.
#[derive(Debug, Clone, Default)]
pub struct GuiOptions {
    /// Start with the surface hidden; interfaces or `--hidden` map
    /// to a `SetVisible(false)` command on startup.
    pub start_hidden: bool,
    /// Effective layer-shell configuration (config `[layer]` merged
    /// with CLI overrides).
    pub layer: LayerConfig,
    /// `--layer window`: force a regular toplevel instead of the
    /// layer-shell surface (development, compositors without
    /// layer-shell).
    pub force_window: bool,
}
