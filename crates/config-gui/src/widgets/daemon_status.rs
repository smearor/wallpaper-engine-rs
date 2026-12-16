//! A bottom-bar pill showing whether an ecosystem daemon is
//! reachable: the daemon's name plus a colored dot.

use crate::i18n::l10n;
use gtk4::Box as GtkBox;
use gtk4::Label;
use gtk4::Orientation;
use gtk4::prelude::*;
use smearor_commons_i18n::LabelI18nExt;
use smearor_commons_i18n::WidgetI18nExt;

/// Name plus status dot for one external daemon.
#[derive(Clone)]
pub struct DaemonStatus {
    /// The row widget.
    pub widget: GtkBox,
    dot: Label,
}

impl DaemonStatus {
    /// Builds the pill; `name_key` is the fluent key of the daemon's
    /// display name. Starts out unreachable until the first probe.
    pub fn new(name_key: impl smearor_commons_i18n::HasL10nKey) -> Self {
        let widget = GtkBox::new(Orientation::Horizontal, 6);
        let name = Label::new_i18n(l10n(), name_key);
        name.add_css_class("dim-label");
        let dot = Label::new(Some("●"));
        widget.append(&name);
        widget.append(&dot);
        let status = Self { widget, dot };
        status.set_available(false);
        status
    }

    /// Green dot on reachable, red otherwise; the tooltip carries
    /// the same information as text.
    pub fn set_available(&self, available: bool) {
        self.dot.remove_css_class("success");
        self.dot.remove_css_class("error");
        self.dot.add_css_class(if available { "success" } else { "error" });
        let key = if available { "daemon-status-online" } else { "daemon-status-offline" };
        self.widget.set_tooltip_i18n(l10n(), key);
    }
}
