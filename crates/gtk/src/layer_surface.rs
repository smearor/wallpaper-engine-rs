use crate::gui_options::GuiOptions;
use gtk4::ApplicationWindow;
use gtk4::gdk::Display;
use gtk4::prelude::*;
use gtk4_layer_shell::Edge;
use gtk4_layer_shell::KeyboardMode;
use gtk4_layer_shell::Layer;
use gtk4_layer_shell::LayerShell;
use smearor_commons_layer::LayerConfig;
use smearor_commons_layer::SmearorLayer;
use tracing::info;
use tracing::warn;

/// Initializes the window as a layer-shell wallpaper surface.
///
/// All four edges are anchored so the surface spans the whole output.
/// `layer` comes from the merged config (global `[layer]` + scene
/// overrides + CLI): the Smearor layer, namespace, monitor pin and
/// exclusive zone (`0` default for a wallpaper - no layout
/// reservation). `KeyboardMode::None` keeps the surface
/// keyboard-free; the empty input region applied in `lib.rs` makes
/// it click-through.
///
/// With `force_window` (CLI `--layer window`) or without compositor
/// support the window falls back to a maximized toplevel.
pub fn init(window: &ApplicationWindow, options: &GuiOptions) {
    if options.force_window {
        window.maximize();
        return;
    }
    if !gtk4_layer_shell::is_supported() {
        warn!("layer-shell not supported - window becomes a regular maximized toplevel");
        window.maximize();
        return;
    }
    let layer = &options.layer;
    let smearor_layer = layer.layer.unwrap_or(SmearorLayer::Bottom);
    info!(?smearor_layer, "layer-shell wallpaper surface enabled");
    window.init_layer_shell();
    window.set_layer(Layer::from(smearor_layer));
    window.set_anchor(Edge::Top, true);
    window.set_anchor(Edge::Bottom, true);
    window.set_anchor(Edge::Left, true);
    window.set_anchor(Edge::Right, true);
    window.set_exclusive_zone(exclusive_zone(layer));
    window.set_namespace(Some(layer.namespace.as_deref().unwrap_or("wallpaper-engine")));
    window.set_keyboard_mode(KeyboardMode::None);
    if let Some(monitor_index) = layer.monitor {
        match Display::default()
            .and_then(|display| display.monitors().item(monitor_index))
            .and_then(|item| item.downcast::<gtk4::gdk::Monitor>().ok())
        {
            Some(monitor) => window.set_monitor(Some(&monitor)),
            None => warn!(monitor_index, "configured monitor not found - compositor picks the output"),
        }
    }
}

/// The exclusive zone for the surface: the configured value, `0`
/// (no reservation) by default for a wallpaper.
fn exclusive_zone(layer: &LayerConfig) -> i32 {
    layer.effective_exclusive_zone().map(|pixels| pixels.0).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exclusive_zone_defaults_to_zero() {
        assert_eq!(exclusive_zone(&LayerConfig::default()), 0);
    }
}
