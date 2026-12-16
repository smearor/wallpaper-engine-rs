//! Rotations view: the `PlaylistRotation` list.
//!
//! Rotations are defined in `config.toml` - the wire protocol has
//! no rotation CRUD (`WallpaperCommand` offers only `SetRotation`).
//! The view therefore activates a rotation as the scene content on
//! row activation and offers a freeze action that pins the current
//! playlist (`setRotation(name, false)`).

use crate::client_state::BridgeEvent;
use crate::client_state::ClientRequest;
use crate::client_state::ClientState;
use crate::i18n::l10n;
use crate::labels::Labels;
use gtk4::Box as GtkBox;
use gtk4::Button;
use gtk4::Label;
use gtk4::ListBox;
use gtk4::ListBoxRow;
use gtk4::Orientation;
use gtk4::ScrolledWindow;
use gtk4::Window;
use gtk4::prelude::*;
use smearor_commons_i18n::WidgetI18nExt;
use smearor_commons_i18n::WithLabelI18nExt;
use std::cell::RefCell;
use std::rc::Rc;
use wallpaper_engine_client::Snapshot;
use wallpaper_engine_client::model::PlaylistId;
use wallpaper_engine_client::model::PlaylistRotation;

/// The rotations page: activates rotations on row activation,
/// "freeze" stops the scheduler on the currently playing playlist.
pub struct RotationsView {
    /// The page widget mounted into the app stack.
    pub widget: GtkBox,
    rotations: RefCell<Vec<PlaylistRotation>>,
    playlists: RefCell<Vec<PlaylistId>>,
    list: ListBox,
    freeze_button: Button,
}

impl RotationsView {
    /// Builds the view and registers its `stateChanged` listener.
    pub fn new(state: Rc<ClientState>, _window: &Window) -> Rc<Self> {
        let widget = GtkBox::new(Orientation::Vertical, 6);

        let toolbar = GtkBox::new(Orientation::Horizontal, 6);
        toolbar.set_margin_top(12);
        toolbar.set_margin_bottom(6);
        toolbar.set_margin_start(12);
        toolbar.set_margin_end(12);
        let freeze_button = Button::with_label_i18n(l10n(), Labels::ActionFreezeRotation);
        freeze_button.set_tooltip_i18n(l10n(), Labels::ActionFreezeRotationHint);
        freeze_button.set_sensitive(false);
        toolbar.append(&freeze_button);
        widget.append(&toolbar);

        let list = ListBox::new();
        list.set_selection_mode(gtk4::SelectionMode::Single);
        let scrolled = ScrolledWindow::builder().child(&list).vexpand(true).build();
        widget.append(&scrolled);

        let view = Rc::new(Self {
            widget,
            rotations: RefCell::new(Vec::new()),
            playlists: RefCell::new(Vec::new()),
            list: list.clone(),
            freeze_button: freeze_button.clone(),
        });

        let view_weak = Rc::downgrade(&view);
        freeze_button.connect_clicked({
            let (state, view_weak) = (state.clone(), view_weak.clone());
            move |_| {
                let Some(view) = view_weak.upgrade() else {
                    return;
                };
                if let Some(rotation) = view.selected_rotation() {
                    state.send(ClientRequest::SetRotation(rotation.name.clone(), false));
                }
            }
        });
        list.connect_row_selected({
            let view_weak = view_weak.clone();
            move |_, row| {
                if let Some(view) = view_weak.upgrade() {
                    view.freeze_button.set_sensitive(row.is_some());
                }
            }
        });
        list.connect_row_activated({
            let (state, view_weak) = (state.clone(), view_weak.clone());
            move |_, row| {
                let Some(view) = view_weak.upgrade() else {
                    return;
                };
                let index = row.index();
                if index >= 0
                    && let Some(rotation) = view.rotations.borrow().get(index as usize)
                {
                    state.send(ClientRequest::SetRotation(rotation.name.clone(), true));
                }
            }
        });

        state.listen(move |event| {
            let Some(view) = view_weak.upgrade() else {
                return;
            };
            if let BridgeEvent::Snapshot(snapshot) = event {
                view.rebuild(snapshot);
            }
        });
        view
    }

    fn selected_rotation(&self) -> Option<PlaylistRotation> {
        let row = self.list.selected_row()?;
        if row.index() < 0 {
            return None;
        }
        self.rotations.borrow().get(row.index() as usize).cloned()
    }

    fn rebuild(&self, snapshot: &Snapshot) {
        let selected_name = self.selected_rotation().map(|rotation| rotation.name);
        *self.playlists.borrow_mut() = snapshot.playlists.iter().map(|playlist| playlist.id.clone()).collect();
        *self.rotations.borrow_mut() = snapshot.rotations.clone();
        while let Some(child) = self.list.first_child() {
            self.list.remove(&child);
        }
        for rotation in snapshot.rotations.iter() {
            let row_box = GtkBox::new(Orientation::Horizontal, 8);
            row_box.set_margin_top(6);
            row_box.set_margin_bottom(6);
            row_box.set_margin_start(12);
            row_box.set_margin_end(12);
            let name = Label::new(Some(rotation.name.as_str()));
            name.set_halign(gtk4::Align::Start);
            row_box.append(&name);
            let entries_text = rotation
                .entries
                .iter()
                .map(|entry| format!("{} ({}s)", entry.playlist, entry.duration.as_secs()))
                .collect::<Vec<_>>()
                .join(" → ");
            let detail = Label::new(Some(&entries_text));
            detail.set_hexpand(true);
            detail.set_halign(gtk4::Align::Start);
            detail.set_ellipsize(gtk4::pango::EllipsizeMode::End);
            detail.add_css_class("dim-label");
            row_box.append(&detail);
            let row = ListBoxRow::new();
            row.set_child(Some(&row_box));
            self.list.append(&row);
            if selected_name.as_ref() == Some(&rotation.name) {
                self.list.select_row(Some(&row));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wallpaper_engine_client::model::RotationEntry;
    use wallpaper_engine_client::model::RotationInterval;
    use wallpaper_engine_client::model::RotationName;

    #[test]
    fn entries_format_for_rows() {
        let rotation = PlaylistRotation::new(
            RotationName::new("day"),
            vec![RotationEntry {
                playlist: PlaylistId::new("sun"),
                duration: RotationInterval::from_secs(60).expect("positive"),
            }],
            wallpaper_engine_client::model::TransitionKind::Crossfade,
        );
        let text = rotation
            .entries
            .iter()
            .map(|entry| format!("{} ({}s)", entry.playlist, entry.duration.as_secs()))
            .collect::<Vec<_>>()
            .join(" → ");
        assert_eq!(text, "sun (60s)");
    }
}
