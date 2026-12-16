//! The stack views of the configuration app.

pub mod item_editor;
pub mod now_playing;
pub mod playlist_editor;
pub mod playlists;
pub mod rotations;
pub mod scene_editor;
pub mod scenes;

use crate::i18n::l10n;
use crate::labels::Labels;
use smearor_commons_i18n::fl;
use wallpaper_engine_client::model::FitMode;
use wallpaper_engine_client::model::PlayOrder;
use wallpaper_engine_client::model::PlaylistKind;
use wallpaper_engine_client::model::RepeatMode;
use wallpaper_engine_client::model::SmearorLayer;
use wallpaper_engine_client::model::TransitionKind;
use wallpaper_engine_client::model::WallpaperSource;

/// All transition kinds in dropdown order.
pub(crate) const TRANSITION_KINDS: &[TransitionKind] = &[
    TransitionKind::None,
    TransitionKind::Fade,
    TransitionKind::Crossfade,
    TransitionKind::Slide,
    TransitionKind::Zoom,
    TransitionKind::Rotate,
];

/// All play orders in dropdown order.
pub(crate) const PLAY_ORDERS: &[PlayOrder] = &[PlayOrder::Sequential, PlayOrder::Shuffle];

/// All repeat modes in dropdown order.
pub(crate) const REPEAT_MODES: &[RepeatMode] = &[RepeatMode::Off, RepeatMode::One, RepeatMode::All];

/// All playlist kinds in dropdown order.
pub(crate) const PLAYLIST_KINDS: &[PlaylistKind] = &[PlaylistKind::Video, PlaylistKind::Image, PlaylistKind::Effect, PlaylistKind::Mixed];

/// All fit modes in dropdown order.
pub(crate) const FIT_MODES: &[FitMode] = &[FitMode::Fill, FitMode::Fit, FitMode::Stretch, FitMode::Tile];

/// Layer choices for a photo-book item - index 0 leaves the daemon's
/// own display setting alone (`None` on the wire).
pub(crate) const PHOTO_BOOK_LAYERS: &[Option<SmearorLayer>] = &[
    None,
    Some(SmearorLayer::Background),
    Some(SmearorLayer::Bottom),
    Some(SmearorLayer::Top),
    Some(SmearorLayer::Overlay),
];

/// Localized label of a transition kind.
pub(crate) fn transition_label(kind: TransitionKind) -> String {
    fl!(l10n(), kind)
}

/// Localized label of a play order.
pub(crate) fn play_order_label(order: PlayOrder) -> String {
    fl!(l10n(), order)
}

/// Localized label of a repeat mode.
pub(crate) fn repeat_mode_label(mode: RepeatMode) -> String {
    fl!(l10n(), mode)
}

/// Localized label of a playlist kind.
pub(crate) fn playlist_kind_label(kind: PlaylistKind) -> String {
    fl!(l10n(), kind)
}

/// Localized label of a fit mode.
pub(crate) fn fit_mode_label(mode: FitMode) -> String {
    fl!(l10n(), mode)
}

/// Localized label of a photo-book layer choice.
pub(crate) fn layer_label(layer: Option<SmearorLayer>) -> String {
    match layer {
        None => fl!(l10n(), Labels::LayerDefault),
        Some(layer) => fl!(l10n(), layer),
    }
}

/// One-line description of a wallpaper source for list rows.
pub(crate) fn describe_source(source: &WallpaperSource) -> String {
    match source {
        WallpaperSource::Video { path } => format!("{}: {}", fl!(l10n(), source), path),
        WallpaperSource::Image { path } => format!("{}: {}", fl!(l10n(), source), path),
        WallpaperSource::Effect { name, .. } => format!("{}: {}", fl!(l10n(), source), name),
        WallpaperSource::Application { app, args } => {
            if args.is_empty() {
                format!("{}: {}", fl!(l10n(), source), app)
            } else {
                format!("{}: {} {}", fl!(l10n(), source), app, args.join(" "))
            }
        }
        WallpaperSource::PhotoBook { profile, .. } => match profile {
            Some(profile) => format!("{}: {}", fl!(l10n(), "source-photo-book"), profile),
            None => fl!(l10n(), "source-photo-book"),
        },
        WallpaperSource::Menu { menu } => format!("{}: {}", fl!(l10n(), source), menu),
    }
}

/// Index of `value` in `list` (0 when absent - dropdowns need a
/// valid selection even for wire values outside the known set).
pub(crate) fn index_of<T: PartialEq>(list: &[T], value: &T) -> u32 {
    list.iter().position(|entry| entry == value).map(|index| index as u32).unwrap_or(0)
}
