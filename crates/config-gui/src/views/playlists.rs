//! Playlists view: the playlist list with New/Edit/Remove actions.

use crate::client_state::BridgeEvent;
use crate::client_state::ClientRequest;
use crate::client_state::ClientState;
use crate::error::confirm_remove;
use crate::i18n::l10n;
use crate::labels::Labels;
use crate::views::playlist_editor::PlaylistEditor;
use crate::views::playlist_kind_label;
use gtk4::Box as GtkBox;
use gtk4::Button;
use gtk4::Label;
use gtk4::ListBox;
use gtk4::ListBoxRow;
use gtk4::Orientation;
use gtk4::ScrolledWindow;
use gtk4::Window;
use gtk4::prelude::*;
use smearor_commons_i18n::LabelI18nExt;
use smearor_commons_i18n::WithLabelI18nExt;
use std::cell::RefCell;
use std::rc::Rc;
use wallpaper_engine_client::Snapshot;
use wallpaper_engine_client::model::Playlist;

/// The playlists page: kind and item count per playlist, the active
/// one marked, edit/remove on the selected row.
pub struct PlaylistsView {
    /// The page widget mounted into the app stack.
    pub widget: GtkBox,
    playlists: RefCell<Vec<Playlist>>,
    list: ListBox,
    activate_button: Button,
    edit_button: Button,
    remove_button: Button,
}

impl PlaylistsView {
    /// Builds the view and registers its `stateChanged` listener.
    pub fn new(state: Rc<ClientState>, window: &Window) -> Rc<Self> {
        let widget = GtkBox::new(Orientation::Vertical, 6);

        let toolbar = GtkBox::new(Orientation::Horizontal, 6);
        toolbar.set_margin_top(12);
        toolbar.set_margin_bottom(6);
        toolbar.set_margin_start(12);
        toolbar.set_margin_end(12);
        let activate_button = Button::with_label_i18n(l10n(), Labels::ActionActivate);
        let new_button = Button::with_label_i18n(l10n(), Labels::ActionNew);
        let edit_button = Button::with_label_i18n(l10n(), Labels::ActionEdit);
        let remove_button = Button::with_label_i18n(l10n(), Labels::ActionRemove);
        remove_button.add_css_class("destructive-action");
        activate_button.set_sensitive(false);
        edit_button.set_sensitive(false);
        remove_button.set_sensitive(false);
        toolbar.append(&activate_button);
        toolbar.append(&new_button);
        toolbar.append(&edit_button);
        toolbar.append(&remove_button);
        widget.append(&toolbar);

        let list = ListBox::new();
        list.set_selection_mode(gtk4::SelectionMode::Single);
        let scrolled = ScrolledWindow::builder().child(&list).vexpand(true).build();
        widget.append(&scrolled);

        let view = Rc::new(Self {
            widget,
            playlists: RefCell::new(Vec::new()),
            list: list.clone(),
            activate_button: activate_button.clone(),
            edit_button: edit_button.clone(),
            remove_button: remove_button.clone(),
        });

        let parent = window.clone();
        activate_button.connect_clicked({
            let (state, view_weak) = (state.clone(), Rc::downgrade(&view));
            move |_| {
                let Some(view) = view_weak.upgrade() else {
                    return;
                };
                if let Some(playlist) = view.selected_playlist() {
                    state.send(ClientRequest::SetPlaylist(playlist.id.clone()));
                }
            }
        });
        new_button.connect_clicked({
            let (state, parent) = (state.clone(), parent.clone());
            move |_| PlaylistEditor::open(&parent, state.clone(), None)
        });
        edit_button.connect_clicked({
            let (state, parent, view_weak) = (state.clone(), parent.clone(), Rc::downgrade(&view));
            move |_| {
                let Some(view) = view_weak.upgrade() else {
                    return;
                };
                if let Some(playlist) = view.selected_playlist() {
                    PlaylistEditor::open(&parent, state.clone(), Some(playlist));
                }
            }
        });
        remove_button.connect_clicked({
            let (state, parent, view_weak) = (state.clone(), parent.clone(), Rc::downgrade(&view));
            move |_| {
                let Some(view) = view_weak.upgrade() else {
                    return;
                };
                if let Some(playlist) = view.selected_playlist() {
                    confirm_remove(Some(&parent), playlist.name.as_str(), {
                        let state = state.clone();
                        move || state.send(ClientRequest::RemovePlaylist(playlist.id.clone()))
                    });
                }
            }
        });
        list.connect_row_selected({
            let view_weak = Rc::downgrade(&view);
            move |_, row| {
                if let Some(view) = view_weak.upgrade() {
                    let has_selection = row.is_some();
                    view.activate_button.set_sensitive(has_selection);
                    view.edit_button.set_sensitive(has_selection);
                    view.remove_button.set_sensitive(has_selection);
                }
            }
        });
        // Double-click opens the editor - same as Edit.
        list.connect_row_activated({
            let (state, parent, view_weak) = (state.clone(), parent.clone(), Rc::downgrade(&view));
            move |_, _| {
                let Some(view) = view_weak.upgrade() else {
                    return;
                };
                if let Some(playlist) = view.selected_playlist() {
                    PlaylistEditor::open(&parent, state.clone(), Some(playlist));
                }
            }
        });

        state.listen({
            let view_weak = Rc::downgrade(&view);
            move |event| {
                let Some(view) = view_weak.upgrade() else {
                    return;
                };
                if let BridgeEvent::Snapshot(snapshot) = event {
                    view.rebuild(snapshot);
                }
            }
        });
        view
    }

    fn selected_playlist(&self) -> Option<Playlist> {
        let row = self.list.selected_row()?;
        if row.index() < 0 {
            return None;
        }
        self.playlists.borrow().get(row.index() as usize).cloned()
    }

    fn rebuild(&self, snapshot: &Snapshot) {
        let selected_id = self.selected_playlist().map(|playlist| playlist.id);
        *self.playlists.borrow_mut() = snapshot.playlists.clone();
        while let Some(child) = self.list.first_child() {
            self.list.remove(&child);
        }
        for playlist in snapshot.playlists.iter() {
            let row_box = GtkBox::new(Orientation::Horizontal, 8);
            row_box.set_margin_top(6);
            row_box.set_margin_bottom(6);
            row_box.set_margin_start(12);
            row_box.set_margin_end(12);
            let name = Label::new(Some(playlist.name.as_str()));
            name.set_halign(gtk4::Align::Start);
            row_box.append(&name);
            let detail = Label::new(Some(&format!("{} · {}", playlist_kind_label(playlist.kind), playlist.items.len())));
            detail.set_hexpand(true);
            detail.set_halign(gtk4::Align::Start);
            detail.add_css_class("dim-label");
            row_box.append(&detail);
            if snapshot.active_playlist.as_ref() == Some(&playlist.id) {
                row_box.append(&Label::new_i18n(l10n(), Labels::ActiveMark));
            }
            let row = ListBoxRow::new();
            row.set_child(Some(&row_box));
            self.list.append(&row);
            if selected_id.as_ref() == Some(&playlist.id) {
                self.list.select_row(Some(&row));
            }
        }
    }
}
