use clap::Parser;
use smearor_commons_geometry::Pixels;
use smearor_commons_layer::LayerConfig;
use smearor_commons_layer::SmearorLayer;
use std::path::PathBuf;

/// Command line arguments for `wallpaperd`.
#[derive(Debug, Parser)]
#[command(name = "wallpaperd", about = "Smearor wallpaper engine daemon", version)]
pub struct Args {
    /// Path to the TOML configuration file. Defaults to
    /// `$XDG_CONFIG_HOME/wallpaper-engine/config.toml`
    /// (`~/.config/wallpaper-engine/config.toml`).
    #[arg(long)]
    pub config: Option<PathBuf>,
    /// Run without the rendering surface: engine and interfaces stay
    /// up, nothing is drawn. Equivalent to starting `Suspended`
    /// without needing a resume.
    #[arg(long)]
    pub headless: bool,
    /// Start with the surface hidden (a `SetVisible(false)` command
    /// right after startup).
    #[arg(long)]
    pub hidden: bool,
    /// Render into a regular maximized toplevel instead of a
    /// layer-shell surface (compositors without layer-shell support,
    /// development).
    #[arg(long)]
    pub window: bool,
    /// Override the layer-shell layer from the configuration.
    #[arg(long)]
    pub layer: Option<SmearorLayer>,
    /// Override the layer-shell namespace.
    #[arg(long)]
    pub namespace: Option<String>,
    /// Pin the surface to this monitor index.
    #[arg(long)]
    pub monitor: Option<u32>,
    /// Override the layer-shell exclusive zone (pixels).
    #[arg(long)]
    pub exclusive_zone: Option<i32>,
    /// Deterministic seed for playlist shuffle.
    #[arg(long, default_value_t = 0)]
    pub seed: u64,
}

impl Args {
    /// The config path: the `--config` value or the XDG default.
    pub fn config_path(&self) -> PathBuf {
        self.config.clone().unwrap_or_else(default_config_path)
    }

    /// The CLI-provided layer overrides, for `LayerConfig::merge`
    /// on top of the engine-side (global + scene) configuration.
    pub fn layer_overrides(&self) -> LayerConfig {
        LayerConfig {
            layer: self.layer,
            namespace: self.namespace.clone(),
            monitor: self.monitor,
            exclusive_zone: self.exclusive_zone.map(Pixels),
        }
    }
}

/// `$XDG_CONFIG_HOME/wallpaper-engine/config.toml`, falling back to
/// `$HOME/.config/...`.
fn default_config_path() -> PathBuf {
    let base = std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .ok()
        .or_else(|| std::env::var("HOME").ok().map(|home| PathBuf::from(home).join(".config")));
    match base {
        Some(base) => base.join("wallpaper-engine").join("config.toml"),
        None => PathBuf::from("config.toml"),
    }
}
