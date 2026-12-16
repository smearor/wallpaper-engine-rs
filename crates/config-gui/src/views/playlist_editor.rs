//! Playlist editor: modal window editing a draft `Playlist` -
//! name/kind/order/repeat/default-duration plus the item list with
//! add, reorder, edit and remove.

use crate::client_state::ClientRequest;
use crate::client_state::ClientState;
use crate::error::GuiError;
use crate::error::show_error;
use crate::i18n::l10n;
use crate::labels::Labels;
use crate::views::PLAY_ORDERS;
use crate::views::PLAYLIST_KINDS;
use crate::views::REPEAT_MODES;
use crate::views::index_of;
use crate::views::item_editor::IMAGE_SUFFIXES;
use crate::views::item_editor::ItemEditor;
use crate::views::item_editor::VIDEO_SUFFIXES;
use crate::views::item_editor::pick_file;
use crate::views::play_order_label;
use crate::views::playlist_kind_label;
use crate::views::repeat_mode_label;
use crate::widgets::duration_row::DurationRow;
use crate::widgets::item_row::ItemRow;
use gtk4::Box as GtkBox;
use gtk4::Button;
use gtk4::DropDown;
use gtk4::Entry;
use gtk4::Grid;
use gtk4::Label;
use gtk4::ListBox;
use gtk4::Orientation;
use gtk4::ScrolledWindow;
use gtk4::Window;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use smearor_commons_i18n::LabelI18nExt;
use smearor_commons_i18n::WithLabelI18nExt;
use smearor_commons_i18n::fl;
use std::cell::RefCell;
use std::rc::Rc;
use wallpaper_engine_client::model::EffectName;
use wallpaper_engine_client::model::EffectParams;
use wallpaper_engine_client::model::ImagePath;
use wallpaper_engine_client::model::Playlist;
use wallpaper_engine_client::model::PlaylistId;
use wallpaper_engine_client::model::PlaylistItem;
use wallpaper_engine_client::model::PlaylistKind;
use wallpaper_engine_client::model::PlaylistName;
use wallpaper_engine_client::model::VideoPath;
use wallpaper_engine_client::model::WallpaperId;
use wallpaper_engine_client::model::WallpaperSource;

/// Item sources the Add buttons can create.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SourceChoice {
    /// A video file picked via `FileDialog`.
    Video,
    /// An image file picked via `FileDialog`.
    Image,
    /// A procedural effect - edited in the item editor.
    Effect,
    /// An external application - edited in the item editor.
    Application,
    /// The photo-book daemon - edited in the item editor.
    PhotoBook,
    /// A background menu - edited in the item editor.
    Menu,
}

/// The source choices a playlist kind allows.
fn allowed_sources(kind: PlaylistKind) -> &'static [SourceChoice] {
    match kind {
        PlaylistKind::Video => &[SourceChoice::Video],
        PlaylistKind::Image => &[SourceChoice::Image],
        PlaylistKind::Effect => &[SourceChoice::Effect],
        PlaylistKind::Mixed => &[
            SourceChoice::Video,
            SourceChoice::Image,
            SourceChoice::Effect,
            SourceChoice::Application,
            SourceChoice::PhotoBook,
            SourceChoice::Menu,
        ],
    }
}

fn source_choice_label(choice: SourceChoice) -> String {
    fl!(l10n(), choice)
}

/// The modal playlist editor window.
pub struct PlaylistEditor;

impl PlaylistEditor {
    /// Opens the editor; `existing` pre-fills the draft (name locked,
    /// because the id derives from the name server-side).
    pub fn open(parent: &Window, state: Rc<ClientState>, existing: Option<Playlist>) {
        let editing = existing.is_some();
        let playlist = existing.unwrap_or_else(|| Playlist::new(PlaylistId::new(""), PlaylistName::new(""), PlaylistKind::Mixed));
        let items = Rc::new(RefCell::new(playlist.items.clone()));

        // FileDialogs need a real window; the dialog presents over it.
        let host = parent.clone();
        let title = fl!(
            l10n(),
            if editing {
                Labels::EditorPlaylistTitleEdit
            } else {
                Labels::EditorPlaylistTitleNew
            }
        );
        let dialog = adw::Dialog::builder().title(&title).content_width(560).content_height(560).build();
        let toolbar = adw::ToolbarView::new();
        let header = adw::HeaderBar::new();
        header.set_title_widget(Some(&adw::WindowTitle::new(&title, "")));
        toolbar.add_top_bar(&header);
        let root = GtkBox::new(Orientation::Vertical, 12);
        root.set_margin_top(18);
        root.set_margin_bottom(18);
        root.set_margin_start(18);
        root.set_margin_end(18);
        toolbar.set_content(Some(&root));
        dialog.set_child(Some(&toolbar));

        let grid = Grid::new();
        grid.set_row_spacing(8);
        grid.set_column_spacing(12);
        root.append(&grid);

        grid.attach(&field_label(Labels::FieldName), 0, 0, 1, 1);
        let name_entry = Entry::builder().text(playlist.name.as_str()).editable(!editing).hexpand(true).build();
        grid.attach(&name_entry, 1, 0, 1, 1);

        let kind_labels: Vec<String> = PLAYLIST_KINDS.iter().map(|kind| playlist_kind_label(*kind)).collect();
        let kind_refs: Vec<&str> = kind_labels.iter().map(String::as_str).collect();
        let kind_dropdown = DropDown::from_strings(&kind_refs);
        kind_dropdown.set_selected(index_of(PLAYLIST_KINDS, &playlist.kind));
        grid.attach(&field_label(Labels::FieldKind), 0, 1, 1, 1);
        grid.attach(&kind_dropdown, 1, 1, 1, 1);

        let order_labels: Vec<String> = PLAY_ORDERS.iter().map(|order| play_order_label(*order)).collect();
        let order_refs: Vec<&str> = order_labels.iter().map(String::as_str).collect();
        let order_dropdown = DropDown::from_strings(&order_refs);
        order_dropdown.set_selected(index_of(PLAY_ORDERS, &playlist.order));
        grid.attach(&field_label(Labels::FieldOrder), 0, 2, 1, 1);
        grid.attach(&order_dropdown, 1, 2, 1, 1);

        let repeat_labels: Vec<String> = REPEAT_MODES.iter().map(|mode| repeat_mode_label(*mode)).collect();
        let repeat_refs: Vec<&str> = repeat_labels.iter().map(String::as_str).collect();
        let repeat_dropdown = DropDown::from_strings(&repeat_refs);
        repeat_dropdown.set_selected(index_of(REPEAT_MODES, &playlist.repeat));
        grid.attach(&field_label(Labels::FieldRepeat), 0, 3, 1, 1);
        grid.attach(&repeat_dropdown, 1, 3, 1, 1);

        grid.attach(&field_label(Labels::FieldDefaultDuration), 0, 4, 1, 1);
        let duration_row = DurationRow::new(playlist.default_duration);
        grid.attach(&duration_row.widget, 1, 4, 1, 1);

        // The add buttons - one per source choice, sensitivity
        // follows the selected kind.
        let add_row = GtkBox::new(Orientation::Horizontal, 6);
        add_row.append(&Label::new_i18n(l10n(), Labels::FieldItems));
        let mut add_buttons = Vec::new();
        for choice in [
            SourceChoice::Video,
            SourceChoice::Image,
            SourceChoice::Effect,
            SourceChoice::Application,
            SourceChoice::PhotoBook,
            SourceChoice::Menu,
        ] {
            let button = Button::with_label(&format!("+ {}", source_choice_label(choice)));
            let (dialog, host, items) = (dialog.clone(), host.clone(), items.clone());
            button.connect_clicked(move |_| add_source(&dialog, &host, items.clone(), choice));
            add_row.append(&button);
            add_buttons.push((choice, button));
        }
        root.append(&add_row);
        let update_add_sensitivity = {
            let add_buttons: Rc<Vec<(SourceChoice, Button)>> = Rc::new(add_buttons);
            let kind_dropdown = kind_dropdown.clone();
            Rc::new(move || {
                let kind = PLAYLIST_KINDS[kind_dropdown.selected() as usize];
                let allowed = allowed_sources(kind);
                for (choice, button) in add_buttons.iter() {
                    button.set_sensitive(allowed.contains(choice));
                }
            })
        };
        kind_dropdown.connect_selected_notify({
            let update = update_add_sensitivity.clone();
            move |_| update()
        });
        update_add_sensitivity();

        // The item list - rebuilt from the draft vector on every
        // mutation.
        let items_list = ListBox::new();
        items_list.set_selection_mode(gtk4::SelectionMode::None);
        let scrolled = ScrolledWindow::builder().child(&items_list).vexpand(true).min_content_height(160).build();
        root.append(&scrolled);
        rebuild_items(&items_list, &items, &dialog);

        let buttons = GtkBox::new(Orientation::Horizontal, 6);
        buttons.set_halign(gtk4::Align::End);
        buttons.set_margin_top(8);
        let cancel_button = Button::with_label_i18n(l10n(), Labels::ActionCancel);
        let apply_button = Button::with_label_i18n(l10n(), Labels::ActionApply);
        let apply_save_button = Button::with_label_i18n(l10n(), Labels::ActionApplySave);
        apply_save_button.add_css_class("suggested-action");
        buttons.append(&cancel_button);
        buttons.append(&apply_button);
        buttons.append(&apply_save_button);
        root.append(&buttons);

        let dialog_weak = dialog.downgrade();
        cancel_button.connect_clicked(move |_| {
            if let Some(dialog) = dialog_weak.upgrade() {
                dialog.close();
            }
        });
        let duration_row = Rc::new(duration_row);
        for (button, persist) in [(apply_button, false), (apply_save_button, true)] {
            let (state, dialog, items) = (state.clone(), dialog.clone(), items.clone());
            let (name_entry, kind_dropdown, order_dropdown, repeat_dropdown, duration_row) = (
                name_entry.clone(),
                kind_dropdown.clone(),
                order_dropdown.clone(),
                repeat_dropdown.clone(),
                duration_row.clone(),
            );
            button.connect_clicked(move |_| {
                let draft = Playlist {
                    id: PlaylistId::new(name_entry.text().trim()),
                    name: PlaylistName::new(name_entry.text().trim()),
                    kind: PLAYLIST_KINDS[kind_dropdown.selected() as usize],
                    order: PLAY_ORDERS[order_dropdown.selected() as usize],
                    repeat: REPEAT_MODES[repeat_dropdown.selected() as usize],
                    default_duration: duration_row.value(),
                    items: items.borrow().clone(),
                };
                match validate_playlist(&draft) {
                    Ok(()) => {
                        let mut batch = vec![ClientRequest::UpsertPlaylist(Box::new(draft))];
                        if persist {
                            batch.push(ClientRequest::SaveConfig);
                        }
                        state.send_batch(batch);
                        dialog.close();
                    }
                    Err(error) => show_error(Some(&dialog), &error.localized()),
                }
            });
        }
        dialog.present(Some(parent));
    }
}

fn field_label(key: impl smearor_commons_i18n::HasL10nKey) -> Label {
    let label = Label::new_i18n(l10n(), key);
    label.set_halign(gtk4::Align::End);
    label.add_css_class("dim-label");
    label
}

/// Rebuilds the item `ListBox` from the draft vector; each row's
/// buttons mutate the vector and trigger a rebuild.
fn rebuild_items(list: &ListBox, items: &Rc<RefCell<Vec<PlaylistItem>>>, dialog: &adw::Dialog) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
    let count = items.borrow().len();
    for index in 0..count {
        let item = items.borrow()[index].clone();
        let row = ItemRow::new(
            &item,
            index == 0,
            index + 1 == count,
            {
                let (items, list, dialog) = (items.clone(), list.clone(), dialog.clone());
                move || {
                    if index > 0 {
                        items.borrow_mut().swap(index, index - 1);
                        rebuild_items(&list, &items, &dialog);
                    }
                }
            },
            {
                let (items, list, dialog) = (items.clone(), list.clone(), dialog.clone());
                move || {
                    if index + 1 < items.borrow().len() {
                        items.borrow_mut().swap(index, index + 1);
                        rebuild_items(&list, &items, &dialog);
                    }
                }
            },
            {
                let (items, list, dialog) = (items.clone(), list.clone(), dialog.clone());
                move || {
                    let draft = items.borrow().get(index).cloned();
                    if let Some(draft) = draft {
                        let (items, list, editor_dialog, rebuild_dialog) = (items.clone(), list.clone(), dialog.clone(), dialog.clone());
                        ItemEditor::open(&editor_dialog, draft, move |edited| {
                            if index < items.borrow().len() {
                                items.borrow_mut()[index] = edited;
                            }
                            rebuild_items(&list, &items, &rebuild_dialog);
                        });
                    }
                }
            },
            {
                let (items, list, dialog) = (items.clone(), list.clone(), dialog.clone());
                move || {
                    if index < items.borrow().len() {
                        items.borrow_mut().remove(index);
                        rebuild_items(&list, &items, &dialog);
                    }
                }
            },
        );
        list.append(&row.widget);
    }
}

/// Starts the add flow for `choice`: file dialog for files, the
/// item editor for parameterized sources.
fn add_source(dialog: &adw::Dialog, host: &Window, items: Rc<RefCell<Vec<PlaylistItem>>>, choice: SourceChoice) {
    match choice {
        SourceChoice::Video => pick_file(Some(host), VIDEO_SUFFIXES, move |path| {
            items
                .borrow_mut()
                .push(PlaylistItem::new(fresh_id(), WallpaperSource::Video { path: VideoPath::new(path) }));
        }),
        SourceChoice::Image => pick_file(Some(host), IMAGE_SUFFIXES, move |path| {
            items
                .borrow_mut()
                .push(PlaylistItem::new(fresh_id(), WallpaperSource::Image { path: ImagePath::new(path) }));
        }),
        _ => {
            let draft = PlaylistItem::new(
                fresh_id(),
                match choice {
                    SourceChoice::Effect => WallpaperSource::Effect {
                        name: EffectName::new(""),
                        params: EffectParams::empty(),
                    },
                    SourceChoice::Application => WallpaperSource::Application {
                        app: wallpaper_engine_client::model::ApplicationRef::new(""),
                        args: Vec::new(),
                    },
                    SourceChoice::PhotoBook => WallpaperSource::PhotoBook {
                        profile: None,
                        image_folder: None,
                        layer: None,
                    },
                    SourceChoice::Menu => WallpaperSource::Menu {
                        menu: wallpaper_engine_client::model::MenuRef::new(""),
                    },
                    SourceChoice::Video | SourceChoice::Image => unreachable!("files take the picker path"),
                },
            );
            ItemEditor::open(dialog, draft, move |edited| items.borrow_mut().push(edited));
        }
    }
}

fn fresh_id() -> WallpaperId {
    WallpaperId::new(ulid::Ulid::new().to_string())
}

/// Local validation ahead of the daemon round-trip - mirrors the
/// engine's rules (name present, items non-empty, sources fit the
/// kind) so rejects surface as dialogs, not round-trips.
fn validate_playlist(playlist: &Playlist) -> Result<(), GuiError> {
    if playlist.name.as_str().trim().is_empty() {
        return Err(GuiError::EmptyName);
    }
    if playlist.items.is_empty() {
        return Err(GuiError::EmptyPlaylist);
    }
    if playlist.items.iter().any(|item| !item.source.fits_playlist(playlist.kind)) {
        return Err(GuiError::KindMismatch);
    }
    Ok(())
}

impl smearor_commons_i18n::HasL10nKey for SourceChoice {
    fn l10n_key(&self) -> &str {
        match self {
            Self::Video => "source-video",
            Self::Image => "source-image",
            Self::Effect => "source-effect",
            Self::Application => "source-application",
            Self::PhotoBook => "source-photo-book",
            Self::Menu => "source-menu",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wallpaper_engine_client::model::ImagePath;

    fn playlist(name: &str, kind: PlaylistKind, items: Vec<PlaylistItem>) -> Playlist {
        Playlist {
            id: PlaylistId::new(name),
            name: PlaylistName::new(name),
            kind,
            order: wallpaper_engine_client::model::PlayOrder::Sequential,
            repeat: wallpaper_engine_client::model::RepeatMode::All,
            default_duration: None,
            items,
        }
    }

    fn image_item(path: &str) -> PlaylistItem {
        PlaylistItem::new(WallpaperId::new(path), WallpaperSource::Image { path: ImagePath::new(path) })
    }

    #[test]
    fn empty_name_rejected() {
        assert!(matches!(
            validate_playlist(&playlist("", PlaylistKind::Mixed, vec![image_item("a.png")])),
            Err(GuiError::EmptyName)
        ));
        assert!(matches!(
            validate_playlist(&playlist("  ", PlaylistKind::Mixed, vec![image_item("a.png")])),
            Err(GuiError::EmptyName)
        ));
    }

    #[test]
    fn empty_playlist_rejected() {
        assert!(matches!(validate_playlist(&playlist("p", PlaylistKind::Mixed, vec![])), Err(GuiError::EmptyPlaylist)));
    }

    #[test]
    fn kind_mismatch_rejected() {
        let draft = playlist(
            "p",
            PlaylistKind::Image,
            vec![PlaylistItem::new(
                WallpaperId::new("v"),
                WallpaperSource::Video {
                    path: wallpaper_engine_client::model::VideoPath::new("v.mp4"),
                },
            )],
        );
        assert!(matches!(validate_playlist(&draft), Err(GuiError::KindMismatch)));
    }

    #[test]
    fn mixed_accepts_external_sources() {
        let draft = playlist(
            "p",
            PlaylistKind::Mixed,
            vec![PlaylistItem::new(
                WallpaperId::new("pb"),
                WallpaperSource::PhotoBook {
                    profile: None,
                    image_folder: None,
                    layer: None,
                },
            )],
        );
        assert!(validate_playlist(&draft).is_ok());
    }

    #[test]
    fn homogeneous_playlist_passes() {
        assert!(validate_playlist(&playlist("p", PlaylistKind::Image, vec![image_item("a.png"), image_item("b.png")])).is_ok());
    }
}
