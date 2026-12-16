//! Local validation and plumbing errors plus the dialog helper that
//! surfaces them (and daemon-reported failures) to the user.

use crate::i18n::l10n;
use crate::labels::Labels;
use gtk4::Widget;
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita::AlertDialog;
use libadwaita::ResponseAppearance;
use libadwaita::prelude::*;
use smearor_commons_i18n::fl;
use thiserror::Error;

/// Errors raised by draft validation in the editors - reported in a
/// dialog before a daemon round-trip is attempted.
#[derive(Debug, Error)]
pub enum GuiError {
    /// The name field was empty - names derive the server-side id.
    #[error("name must not be empty")]
    EmptyName,
    /// A playlist needs at least one item to be valid.
    #[error("playlist must contain at least one item")]
    EmptyPlaylist,
    /// An item's source does not fit the playlist kind.
    #[error("item source does not fit the playlist kind")]
    KindMismatch,
    /// The effect parameters field is not valid JSON.
    #[error("effect parameters are not valid JSON")]
    InvalidParams,
}

impl GuiError {
    /// The localized message shown in dialogs.
    pub fn localized(&self) -> String {
        match self {
            Self::EmptyName => fl!(l10n(), "error-empty-name"),
            Self::EmptyPlaylist => fl!(l10n(), "error-empty-playlist"),
            Self::KindMismatch => fl!(l10n(), "error-kind-mismatch"),
            Self::InvalidParams => fl!(l10n(), "error-invalid-params"),
        }
    }
}

/// Shows `detail` in an error dialog on `parent`.
pub fn show_error(parent: Option<&impl IsA<Widget>>, detail: &str) {
    AlertDialog::builder()
        .heading(fl!(l10n(), Labels::ErrorTitle))
        .body(detail)
        .build()
        .present(parent);
}

/// Asks for confirmation before a destructive action; the `on_yes`
/// callback runs when the user picks the affirmative button.
pub fn confirm_remove(parent: Option<&impl IsA<Widget>>, name: &str, on_yes: impl Fn() + 'static) {
    let dialog = AlertDialog::builder()
        .heading(fl!(l10n(), Labels::ConfirmRemoveTitle))
        .body(fl!(l10n(), Labels::ConfirmRemoveDetail, name = name))
        .build();
    let (cancel, remove) = (fl!(l10n(), Labels::ActionCancel), fl!(l10n(), Labels::ActionRemove));
    dialog.add_responses(&[("cancel", &cancel), ("remove", &remove)]);
    dialog.set_response_appearance("remove", ResponseAppearance::Destructive);
    dialog.set_default_response(Some("cancel"));
    dialog.set_close_response("cancel");
    let parent = parent.cloned();
    glib::spawn_future_local(async move {
        if dialog.choose_future(parent.as_ref()).await == "remove" {
            on_yes();
        }
    });
}

impl smearor_commons_i18n::HasL10nKey for GuiError {
    fn l10n_key(&self) -> &str {
        match self {
            Self::EmptyName => "error-empty-name",
            Self::EmptyPlaylist => "error-empty-playlist",
            Self::KindMismatch => "error-kind-mismatch",
            Self::InvalidParams => "error-invalid-params",
        }
    }
}
