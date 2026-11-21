use crate::ApplicationRef;
use crate::EffectName;
use crate::EffectParams;
use crate::ImagePath;
use crate::MenuRef;
use crate::PlaylistKind;
use crate::VideoPath;
use serde::Deserialize;
use serde::Serialize;

/// A playable background content.
///
/// All wallpaper kinds are `WallpaperSource` variants and can be
/// combined freely in playlists and scenes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum WallpaperSource {
    /// Video file (GStreamer path).
    Video {
        /// The video file to play.
        path: VideoPath,
    },
    /// Image file.
    Image {
        /// The image file to show.
        path: ImagePath,
    },
    /// Procedural effect with parameters.
    Effect {
        /// Registered effect name (`water`, `space`, ...).
        name: EffectName,
        /// Effect parameters (free-form table merged over defaults).
        params: EffectParams,
    },
    /// Embedded application widget (Phase-9 renderer).
    Application {
        /// Registered application name.
        app: ApplicationRef,
    },
    /// Background menu (Phase-9 renderer, own concept paper).
    Menu {
        /// Registered menu name.
        menu: MenuRef,
    },
}

impl WallpaperSource {
    /// Whether this source may live in a playlist of `kind`.
    ///
    /// `Video`/`Image`/`Effect` playlists are homogeneous;
    /// `Mixed` accepts everything, and `Application`/`Menu` sources
    /// only ever fit `Mixed`.
    pub fn fits_playlist(&self, kind: PlaylistKind) -> bool {
        if kind == PlaylistKind::Mixed {
            return true;
        }
        matches!(
            (self, kind),
            (Self::Video { .. }, PlaylistKind::Video) | (Self::Image { .. }, PlaylistKind::Image) | (Self::Effect { .. }, PlaylistKind::Effect)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn kind_matching() {
        let image = WallpaperSource::Image { path: ImagePath::new("a.jpg") };
        let video = WallpaperSource::Video { path: VideoPath::new("a.mp4") };
        assert!(image.fits_playlist(PlaylistKind::Image));
        assert!(image.fits_playlist(PlaylistKind::Mixed));
        assert!(!image.fits_playlist(PlaylistKind::Video));
        assert!(video.fits_playlist(PlaylistKind::Video));
        let app = WallpaperSource::Application {
            app: ApplicationRef::new("clock"),
        };
        assert!(!app.fits_playlist(PlaylistKind::Image));
        assert!(app.fits_playlist(PlaylistKind::Mixed));
    }

    #[test]
    fn serde_round_trip() {
        let source = WallpaperSource::Effect {
            name: EffectName::new("water"),
            params: EffectParams::new(json!({ "ripple_density": 1.0 })),
        };
        let json = serde_json::to_string(&source).expect("serialize");
        assert_eq!(serde_json::from_str::<WallpaperSource>(&json).expect("deserialize"), source);
    }
}
