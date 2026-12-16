use crate::ApplicationRef;
use crate::EffectName;
use crate::EffectParams;
use crate::ImagePath;
use crate::MenuRef;
use crate::PhotoBookFolder;
use crate::PhotoBookProfile;
use crate::PlaylistKind;
use crate::VideoPath;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_layer::SmearorLayer;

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
    /// External application surface, spawned and supervised through
    /// the process-manager daemon (label `wallpaper-engine:<app>`).
    /// `app` resolves as a `.desktop` entry first and falls back to a
    /// PATH-resolved command.
    Application {
        /// Registered application name.
        app: ApplicationRef,
        /// Extra command-line arguments for the spawn.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        args: Vec<String>,
    },
    /// The photo-book daemon as wallpaper: its engine keeps running
    /// headless while the supervisor suspends/resumes the renderer
    /// via `photo-book-client`. The daemon is spawned through the
    /// process manager when no instance answers the endpoint.
    #[serde(rename = "photo_book")]
    PhotoBook {
        /// Photo-book profile to activate; `None` keeps the daemon's
        /// current one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        profile: Option<PhotoBookProfile>,
        /// Photo pool override; `None` keeps the profile's folder.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        image_folder: Option<PhotoBookFolder>,
        /// Layer-shell layer for the photo-book surface; `None`
        /// leaves the daemon's own display setting alone.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        layer: Option<SmearorLayer>,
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
    /// `Mixed` accepts everything, and `Application`/`PhotoBook`/
    /// `Menu` sources only ever fit `Mixed`.
    pub fn fits_playlist(&self, kind: PlaylistKind) -> bool {
        if kind == PlaylistKind::Mixed {
            return true;
        }
        matches!(
            (self, kind),
            (Self::Video { .. }, PlaylistKind::Video) | (Self::Image { .. }, PlaylistKind::Image) | (Self::Effect { .. }, PlaylistKind::Effect)
        )
    }

    /// Whether the source renders outside the daemon's own surface -
    /// `Application` and `PhotoBook` items are supervised external
    /// processes, `Menu` follows the same shape.
    pub fn is_external(&self) -> bool {
        matches!(self, Self::Application { .. } | Self::PhotoBook { .. } | Self::Menu { .. })
    }
}

impl smearor_commons_i18n::HasL10nKey for WallpaperSource {
    fn l10n_key(&self) -> &str {
        match self {
            Self::Video { .. } => "source-video",
            Self::Image { .. } => "source-image",
            Self::Effect { .. } => "source-effect",
            Self::Application { .. } => "source-application",
            Self::PhotoBook { .. } => "source-photo-book",
            Self::Menu { .. } => "source-menu",
        }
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
            args: Vec::new(),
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
