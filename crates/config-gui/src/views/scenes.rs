//! Scenes view: the scene list with activation and
//! New/Edit/Remove actions.

use crate::client_state::BridgeEvent;
use crate::client_state::ClientRequest;
use crate::client_state::ClientState;
use crate::error::confirm_remove;
use crate::i18n::l10n;
use crate::labels::Labels;
use crate::views::scene_editor::SceneEditor;
use gtk4::Box as GtkBox;
use gtk4::Button;
use gtk4::Label;
use gtk4::ListBox;
use gtk4::Orientation;
use gtk4::ScrolledWindow;
use gtk4::Window;
use gtk4::prelude::*;
use smearor_commons_i18n::LabelI18nExt;
use smearor_commons_i18n::WithLabelI18nExt;
use std::cell::RefCell;
use std::rc::Rc;
use wallpaper_engine_client::Scene;

/// The scenes page: activates scenes on row activation and opens
/// the editor for New/Edit; Remove asks for confirmation first.
pub struct ScenesView {
    /// The page widget mounted into the app stack.
    pub widget: GtkBox,
    scenes: RefCell<Vec<Scene>>,
    active: RefCell<Option<String>>,
    list: ListBox,
    edit_button: Button,
    remove_button: Button,
}

impl ScenesView {
    /// Builds the view and registers its `stateChanged` listener.
    pub fn new(state: Rc<ClientState>, window: &Window) -> Rc<Self> {
        let widget = GtkBox::new(Orientation::Vertical, 6);

        let toolbar = GtkBox::new(Orientation::Horizontal, 6);
        toolbar.set_margin_top(12);
        toolbar.set_margin_bottom(6);
        toolbar.set_margin_start(12);
        toolbar.set_margin_end(12);
        let new_button = Button::with_label_i18n(l10n(), Labels::ActionNew);
        let edit_button = Button::with_label_i18n(l10n(), Labels::ActionEdit);
        let remove_button = Button::with_label_i18n(l10n(), Labels::ActionRemove);
        remove_button.add_css_class("destructive-action");
        edit_button.set_sensitive(false);
        remove_button.set_sensitive(false);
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
            scenes: RefCell::new(Vec::new()),
            active: RefCell::new(None),
            list: list.clone(),
            edit_button: edit_button.clone(),
            remove_button: remove_button.clone(),
        });

        let parent = window.clone();
        new_button.connect_clicked({
            let (state, parent) = (state.clone(), parent.clone());
            move |_| {
                state.with_snapshot(|snapshot| {
                    SceneEditor::open(&parent, state.clone(), None, snapshot.playlists.clone(), snapshot.rotations.clone());
                });
            }
        });
        edit_button.connect_clicked({
            let (state, parent, view_weak) = (state.clone(), parent.clone(), Rc::downgrade(&view));
            move |_| {
                let Some(view) = view_weak.upgrade() else {
                    return;
                };
                if let Some(scene) = view.selected_scene() {
                    state.with_snapshot(|snapshot| {
                        SceneEditor::open(&parent, state.clone(), Some(scene), snapshot.playlists.clone(), snapshot.rotations.clone());
                    });
                }
            }
        });
        remove_button.connect_clicked({
            let (state, parent, view_weak) = (state.clone(), parent.clone(), Rc::downgrade(&view));
            move |_| {
                let Some(view) = view_weak.upgrade() else {
                    return;
                };
                if let Some(scene) = view.selected_scene() {
                    confirm_remove(Some(&parent), scene.name.as_str(), {
                        let state = state.clone();
                        move || state.send(ClientRequest::RemoveScene(scene.id.clone()))
                    });
                }
            }
        });
        list.connect_row_activated({
            let (state, view_weak) = (state.clone(), Rc::downgrade(&view));
            move |_, row| {
                let Some(view) = view_weak.upgrade() else {
                    return;
                };
                let index = row.index();
                if index >= 0
                    && let Some(scene) = view.scenes.borrow().get(index as usize)
                {
                    state.send(ClientRequest::SetScene(scene.id.clone()));
                }
            }
        });
        list.connect_row_selected({
            let view_weak = Rc::downgrade(&view);
            move |_, row| {
                if let Some(view) = view_weak.upgrade() {
                    let has_selection = row.is_some();
                    view.edit_button.set_sensitive(has_selection);
                    view.remove_button.set_sensitive(has_selection);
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

    fn selected_scene(&self) -> Option<Scene> {
        let row = self.list.selected_row()?;
        if row.index() < 0 {
            return None;
        }
        self.scenes.borrow().get(row.index() as usize).cloned()
    }

    fn rebuild(&self, snapshot: &wallpaper_engine_client::Snapshot) {
        // Tick snapshots arrive continuously - rebuild the list but
        // keep the user's selection across rebuilds.
        let selected_id = self.selected_scene().map(|scene| scene.id);
        *self.active.borrow_mut() = Some(snapshot.active_scene.as_str().to_string());
        *self.scenes.borrow_mut() = snapshot.scenes.clone();
        while let Some(child) = self.list.first_child() {
            self.list.remove(&child);
        }
        for scene in snapshot.scenes.iter() {
            let row_box = GtkBox::new(Orientation::Horizontal, 8);
            row_box.set_margin_top(6);
            row_box.set_margin_bottom(6);
            row_box.set_margin_start(12);
            row_box.set_margin_end(12);
            let name = Label::new(Some(scene.name.as_str()));
            name.set_hexpand(true);
            name.set_halign(gtk4::Align::Start);
            row_box.append(&name);
            if scene.id == snapshot.active_scene {
                row_box.append(&Label::new_i18n(l10n(), Labels::ActiveMark));
            }
            let row = gtk4::ListBoxRow::new();
            row.set_child(Some(&row_box));
            self.list.append(&row);
            if selected_id.as_ref() == Some(&scene.id) {
                self.list.select_row(Some(&row));
            }
        }
    }
}
