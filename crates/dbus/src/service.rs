use wallpaper_engine_runtime::WallpaperHandle;

/// The `io.smearor.WallPaperEngine1` object: a thin facade over
/// the runtime handle.
pub struct WallpaperService {
    /// Shared runtime facade - methods dispatch through
    /// `send_confirmed`, properties read the latest snapshot.
    pub(crate) handle: WallpaperHandle,
}

impl WallpaperService {
    /// Creates the service object for `handle`.
    pub fn new(handle: WallpaperHandle) -> Self {
        Self { handle }
    }
}
