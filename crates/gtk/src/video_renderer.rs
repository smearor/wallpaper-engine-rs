use crate::content_renderer::ContentRenderer;
use crate::paths::expand_tilde;
use gtk4::MediaFile;
use gtk4::gdk::Paintable;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use tracing::debug;
use tracing::warn;
use wallpaper_engine_model::PlaybackState;
use wallpaper_engine_model::PlaylistItem;
use wallpaper_engine_model::Volume;
use wallpaper_engine_model::WallpaperSource;
use wallpaper_engine_runtime::WallpaperHandle;

/// Renderer for `WallpaperSource::Video` items: `gtk4::MediaFile`
/// streams, GPU-end-to-end.
///
/// `MediaFile` is a `MediaStream` and a `gdk::Paintable` at once:
/// GStreamer decodes hardware-accelerated (VA-API via `decodebin`
/// autoplug) and hands dmabuf GL textures to GSK - no CPU roundtrip.
/// `loop = true` items map to `MediaStream::set_loop`; a non-looping
/// stream's `ended` signal feeds `WallpaperHandle::notify_item_ended`
/// so the engine advances. A stream error warns and ends the item
/// the same way, skipping broken files instead of stalling.
///
/// Suspend/resume needs no code here: the surface teardown drops the
/// `Picture`s and their paintables, which drops the last `MediaFile`
/// reference and stops the pipeline; `Resume` rebuilds the item from
/// the snapshot (restart - position restore is a later refinement).
pub struct VideoRenderer {
    /// Runtime handle for the renderer end-signal.
    handle: WallpaperHandle,
    /// The `MediaFile` staged by `prefetch` (path + stream) - at
    /// most one; video pipelines are heavyweight.
    prefetched: RefCell<Option<(PathBuf, MediaFile)>>,
    /// The currently shown stream - the target of volume and
    /// play-state commands.
    current: RefCell<Option<MediaFile>>,
}

impl VideoRenderer {
    /// Creates the renderer; `handle` carries the EOS notification
    /// back to the engine.
    pub fn new(handle: WallpaperHandle) -> Self {
        Self {
            handle,
            prefetched: RefCell::new(None),
            current: RefCell::new(None),
        }
    }

    /// Applies `volume` to the current stream (no-op without one).
    pub fn set_volume(&self, volume: Volume) {
        if let Some(media) = self.current.borrow().as_ref() {
            media.set_volume(f64::from(volume.get()));
        }
    }

    /// Applies the playback state to the current stream: `Playing`/
    /// `Paused` toggle `playing`, `Stopped` pauses and rewinds to the
    /// start, `Loading` is a no-op (the stream prepares itself).
    pub fn set_playback(&self, playback: PlaybackState) {
        let Some(media) = self.current.borrow().clone() else { return };
        match playback {
            PlaybackState::Playing => media.set_playing(true),
            PlaybackState::Paused => media.set_playing(false),
            PlaybackState::Stopped => {
                media.set_playing(false);
                media.seek(0);
            }
            PlaybackState::Loading => {}
            PlaybackState::Error => {
                warn!("playback error state - pausing video stream");
                media.set_playing(false);
            }
        }
    }

    /// The video path of `item`, or `None` for non-video sources.
    fn video_path(item: &PlaylistItem) -> Option<PathBuf> {
        match &item.source {
            WallpaperSource::Video { path } => Some(expand_tilde(path.as_path())),
            _ => None,
        }
    }

    /// Takes the prefetched stream for `path`, if one was staged.
    fn take_prefetched(&self, path: &PathBuf) -> Option<MediaFile> {
        match self.prefetched.borrow().as_ref() {
            Some((staged, _)) if staged == path => self.prefetched.borrow_mut().take().map(|(_, media)| media),
            _ => None,
        }
    }

    /// Wires a fresh stream: item loop flag, EOS and error to the
    /// engine's end-signal, and playback start.
    fn wire(&self, media: &MediaFile, item: &PlaylistItem) {
        media.set_loop(item.loop_item);
        let handle = self.handle.clone();
        media.connect_ended_notify(move |_| handle.notify_item_ended());
        let handle = self.handle.clone();
        media.connect_error_notify(move |media| {
            warn!(error = ?media.error(), "video stream error - advancing to next item");
            handle.notify_item_ended();
        });
        media.set_playing(true);
    }
}

impl ContentRenderer for VideoRenderer {
    fn paintable_for(self: &Rc<Self>, item: &PlaylistItem) -> Option<Paintable> {
        let path = Self::video_path(item)?;
        let media = self.take_prefetched(&path).unwrap_or_else(|| {
            debug!(?path, "creating video stream");
            MediaFile::for_filename(&path)
        });
        self.wire(&media, item);
        self.current.replace(Some(media.clone()));
        Some(media.upcast())
    }

    fn prefetch(self: &Rc<Self>, item: &PlaylistItem) {
        let Some(path) = Self::video_path(item) else {
            self.prefetched.borrow_mut().take();
            return;
        };
        if matches!(self.prefetched.borrow().as_ref(), Some((staged, _)) if staged == &path) {
            return;
        }
        debug!(?path, "prefetching video stream");
        self.prefetched.borrow_mut().replace((path.clone(), MediaFile::for_filename(&path)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `MediaFile` constructs and configures without playing - the
    /// pipeline only materializes on realize/play. Skipped where no
    /// display is available (`gtk4::init` needs one).
    #[test]
    fn media_file_constructs_and_configures() {
        if gtk4::init().is_err() {
            eprintln!("skipping - no display available");
            return;
        }
        let media = MediaFile::for_filename("/nonexistent.mp4");
        media.set_loop(true);
        assert!(media.is_loop());
        assert!(!media.is_playing());
    }
}
