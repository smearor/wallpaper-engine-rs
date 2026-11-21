use gtk4::gdk::Paintable;
use std::rc::Rc;
use wallpaper_engine_model::PlaylistItem;

/// One renderer per `WallpaperSource` variant.
///
/// Renderers own the decode/load path of their source type and hand
/// the result back as a `gdk::Paintable` for the transition layer.
/// Phase 2 ships only [`crate::ImageRenderer`]; video, effects,
/// application and menu renderers land in their phases.
pub trait ContentRenderer {
    /// The paintable for `item`, or `None` when the source cannot be
    /// rendered (unsupported variant, missing file, decode error).
    fn paintable_for(self: &Rc<Self>, item: &PlaylistItem) -> Option<Paintable>;

    /// Preloads `item`'s payload outside the frame path (background
    /// thread or async decode) so the upcoming transition does not
    /// stall on I/O.
    fn prefetch(self: &Rc<Self>, item: &PlaylistItem);
}
