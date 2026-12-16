//! A playlist-item row for the playlist editor: source summary,
//! duration/loop detail and up/down/edit/remove buttons.

use crate::i18n::l10n;
use crate::labels::Labels;
use crate::views::describe_source;
use gtk4::Box as GtkBox;
use gtk4::Button;
use gtk4::Label;
use gtk4::Orientation;
use gtk4::prelude::*;
use smearor_commons_i18n::WidgetI18nExt;
use smearor_commons_i18n::fl;
use wallpaper_engine_client::model::PlaylistItem;

/// A row in the playlist editor's item list.
pub struct ItemRow {
    /// The row widget.
    pub widget: GtkBox,
}

impl ItemRow {
    /// Builds the row and wires its buttons to the callbacks.
    /// `first`/`last` disable the respective move button.
    pub fn new(
        item: &PlaylistItem,
        first: bool,
        last: bool,
        on_move_up: impl Fn() + 'static,
        on_move_down: impl Fn() + 'static,
        on_edit: impl Fn() + 'static,
        on_remove: impl Fn() + 'static,
    ) -> Self {
        let widget = GtkBox::new(Orientation::Horizontal, 6);
        widget.set_margin_top(4);
        widget.set_margin_bottom(4);
        widget.set_margin_start(8);
        widget.set_margin_end(8);

        let up_button = Button::from_icon_name("go-up-symbolic");
        up_button.set_tooltip_i18n(l10n(), Labels::ActionMoveUp);
        up_button.set_sensitive(!first);
        let down_button = Button::from_icon_name("go-down-symbolic");
        down_button.set_tooltip_i18n(l10n(), Labels::ActionMoveDown);
        down_button.set_sensitive(!last);
        widget.append(&up_button);
        widget.append(&down_button);

        let text_box = GtkBox::new(Orientation::Vertical, 2);
        text_box.set_hexpand(true);
        text_box.set_halign(gtk4::Align::Start);
        let title = Label::new(Some(&describe_source(&item.source)));
        title.set_halign(gtk4::Align::Start);
        title.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        let mut detail = item
            .duration
            .map(|duration| duration.to_string())
            .unwrap_or_else(|| fl!(l10n(), Labels::DurationDefault));
        if item.loop_item {
            detail = format!("{} · {}", detail, fl!(l10n(), Labels::FieldLoop));
        }
        let detail_label = Label::new(Some(&detail));
        detail_label.set_halign(gtk4::Align::Start);
        detail_label.add_css_class("dim-label");
        text_box.append(&title);
        text_box.append(&detail_label);
        widget.append(&text_box);

        let edit_button = Button::from_icon_name("document-edit-symbolic");
        edit_button.set_tooltip_i18n(l10n(), Labels::ActionEdit);
        let remove_button = Button::from_icon_name("list-remove-symbolic");
        remove_button.add_css_class("destructive-action");
        remove_button.set_tooltip_i18n(l10n(), Labels::ActionRemove);
        widget.append(&edit_button);
        widget.append(&remove_button);

        up_button.connect_clicked(move |_| on_move_up());
        down_button.connect_clicked(move |_| on_move_down());
        edit_button.connect_clicked(move |_| on_edit());
        remove_button.connect_clicked(move |_| on_remove());

        Self { widget }
    }
}
