//! Optional-seconds editor: a checkbox toggles between "inherit the
//! default" and a seconds spin button.

use crate::i18n::l10n;
use crate::labels::Labels;
use gtk4::Box as GtkBox;
use gtk4::CheckButton;
use gtk4::Orientation;
use gtk4::SpinButton;
use gtk4::prelude::*;
use smearor_commons_i18n::WithLabelI18nExt;
use wallpaper_engine_client::model::ItemDuration;

/// A horizontal row editing an optional whole-seconds duration.
/// Unchecked means `None` (fall back to the playlist default / no
/// time limit).
pub struct DurationRow {
    /// The row widget.
    pub widget: GtkBox,
    override_check: CheckButton,
    seconds: SpinButton,
}

impl DurationRow {
    /// Builds the row; `initial` pre-fills check and spin.
    pub fn new(initial: Option<ItemDuration>) -> Self {
        let widget = GtkBox::new(Orientation::Horizontal, 6);
        let override_check = CheckButton::with_label_i18n(l10n(), Labels::DurationOverride);
        let seconds = SpinButton::with_range(1.0, 86_400.0, 1.0);
        seconds.set_sensitive(initial.is_some());
        if let Some(duration) = initial {
            override_check.set_active(true);
            seconds.set_value(duration.as_secs() as f64);
        }
        let seconds_weak = seconds.downgrade();
        override_check.connect_toggled(move |check| {
            if let Some(spin) = seconds_weak.upgrade() {
                spin.set_sensitive(check.is_active());
            }
        });
        widget.append(&override_check);
        widget.append(&seconds);
        Self {
            widget,
            override_check,
            seconds,
        }
    }

    /// The edited duration - `None` when the override is off.
    pub fn value(&self) -> Option<ItemDuration> {
        if self.override_check.is_active() {
            ItemDuration::from_secs(self.seconds.value() as u64).ok()
        } else {
            None
        }
    }
}
