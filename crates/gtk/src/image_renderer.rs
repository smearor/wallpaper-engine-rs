use crate::content_renderer::ContentRenderer;
use gtk4::gdk::Paintable;
use gtk4::gdk::Texture;
use gtk4::glib;
use gtk4::glib::object::Cast;
use std::cell::RefCell;
use std::collections::HashMap;
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;
use wallpaper_engine_model::PlaylistItem;
use wallpaper_engine_model::WallpaperSource;

/// Renderer for `WallpaperSource::Image` items: file decode into a
/// `gdk::Texture` paintable.
///
/// Decoding happens off the frame path: `prefetch` reads the file
/// bytes on a background thread and caches them; `paintable_for`
/// uploads the cached bytes into a `Texture`. A cache miss on the
/// visible item falls back to a synchronous `Texture::from_filename`
/// - documented one-time cost until the prefetch covers it.
pub struct ImageRenderer {
    /// Raw file bytes already read, keyed by expanded path.
    cache: RefCell<HashMap<PathBuf, gtk4::glib::Bytes>>,
    /// Paths a background read is in flight for.
    in_flight: RefCell<HashSet<PathBuf>>,
}

impl Default for ImageRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl ImageRenderer {
    /// Creates an empty renderer.
    pub fn new() -> Self {
        Self {
            cache: RefCell::new(HashMap::new()),
            in_flight: RefCell::new(HashSet::new()),
        }
    }

    /// The image path of `item`, or `None` for non-image sources.
    fn image_path(item: &PlaylistItem) -> Option<PathBuf> {
        match &item.source {
            WallpaperSource::Image { path } => Some(expand_tilde(path.as_path())),
            _ => None,
        }
    }
}

impl ContentRenderer for ImageRenderer {
    fn paintable_for(self: &Rc<Self>, item: &PlaylistItem) -> Option<Paintable> {
        let path = Self::image_path(item)?;
        if let Some(bytes) = self.cache.borrow().get(&path) {
            return Some(Texture::from_bytes(bytes).ok()?.upcast());
        }
        // First paint of a non-prefetched item: synchronous decode.
        // The cache intentionally stays cold for misses - the read
        // already happened here; keeping it would double memory for
        // rarely revisited items.
        Texture::from_filename(&path).ok().map(|texture| texture.upcast())
    }

    fn prefetch(self: &Rc<Self>, item: &PlaylistItem) {
        let Some(path) = Self::image_path(item) else { return };
        if self.cache.borrow().contains_key(&path) || !self.in_flight.borrow_mut().insert(path.clone()) {
            return;
        }
        let this = Rc::clone(self);
        let read_path = path.clone();
        glib::MainContext::default().spawn_local(async move {
            let bytes = gtk4::gio::spawn_blocking(move || std::fs::read(&read_path).ok().map(glib::Bytes::from_owned))
                .await
                .ok()
                .flatten();
            this.in_flight.borrow_mut().remove(&path);
            if let Some(bytes) = bytes {
                this.cache.borrow_mut().insert(path, bytes);
            }
        });
    }
}

/// Expands a leading `~/` against `$HOME`; other paths pass through.
fn expand_tilde(path: &std::path::Path) -> PathBuf {
    match path.to_str() {
        Some(rest) if rest == "~" || rest.starts_with("~/") => std::env::var("HOME")
            .map(|home| PathBuf::from(home).join(rest.trim_start_matches("~/")))
            .unwrap_or_else(|_| path.to_path_buf()),
        _ => path.to_path_buf(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_tilde_to_home() {
        let expanded = expand_tilde(std::path::Path::new("~/Pictures/a.jpg"));
        let home = std::env::var("HOME").expect("HOME set");
        assert_eq!(expanded, PathBuf::from(home).join("Pictures/a.jpg"));
    }

    #[test]
    fn absolute_paths_pass_through() {
        let path = std::path::Path::new("/opt/wall/a.jpg");
        assert_eq!(expand_tilde(path), PathBuf::from("/opt/wall/a.jpg"));
    }
}
