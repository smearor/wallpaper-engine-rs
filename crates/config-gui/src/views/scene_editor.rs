//! Scene editor: modal window editing a draft `client::Scene`;
//! "Apply" sends `upsertScene`, "Apply & Save" adds `saveConfig`.

use crate::client_state::ClientRequest;
use crate::client_state::ClientState;
use crate::error::GuiError;
use crate::error::show_error;
use crate::i18n::l10n;
use crate::labels::Labels;
use crate::views::TRANSITION_KINDS;
use crate::views::index_of;
use crate::views::transition_label;
use gtk4::Box as GtkBox;
use gtk4::Button;
use gtk4::DropDown;
use gtk4::Entry;
use gtk4::Grid;
use gtk4::Label;
use gtk4::Orientation;
use gtk4::SpinButton;
use gtk4::Window;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use smearor_commons_geometry::Rotation;
use smearor_commons_i18n::LabelI18nExt;
use smearor_commons_i18n::WithLabelI18nExt;
use smearor_commons_i18n::fl;
use smearor_commons_layout::Seat;
use smearor_commons_layout::TableAnchor;
use smearor_commons_layout::TableSide;
use std::rc::Rc;
use wallpaper_engine_client::model::Playlist;
use wallpaper_engine_client::model::PlaylistId;
use wallpaper_engine_client::model::PlaylistRotation;
use wallpaper_engine_client::model::Scene;
use wallpaper_engine_client::model::SceneContent;
use wallpaper_engine_client::model::SceneId;
use wallpaper_engine_client::model::SceneName;
use wallpaper_engine_client::model::SceneOrientation;
use wallpaper_engine_client::model::Transition;
use wallpaper_engine_client::model::TransitionDuration;
use wallpaper_engine_client::model::TransitionKind;

/// Seat choices in the orientation dropdown, in order; the last
/// dropdown entry switches to the free-degrees spin button.
const SEAT_SIDES: &[TableSide] = &[TableSide::Bottom, TableSide::Left, TableSide::Top, TableSide::Right];

/// The modal scene editor window.
pub struct SceneEditor;

impl SceneEditor {
    /// Opens the editor; `existing` pre-fills the draft (name locked,
    /// because the id derives from the name server-side). The wire
    /// `client::Scene` omits `layer` - the draft carries the default
    /// `LayerConfig`, which the server drops on `upsertScene` anyway.
    pub fn open(
        parent: &Window,
        state: Rc<ClientState>,
        existing: Option<wallpaper_engine_client::Scene>,
        playlists: Vec<Playlist>,
        rotations: Vec<PlaylistRotation>,
    ) {
        let editing = existing.is_some();
        let scene = existing
            .map(|scene| {
                let mut draft = Scene::new(scene.id, scene.name, scene.content);
                draft.orientation = scene.orientation;
                draft.transition = scene.transition;
                draft
            })
            .unwrap_or_else(|| {
                Scene::new(
                    SceneId::new(""),
                    SceneName::new(""),
                    SceneContent::Playlist(playlists.first().map(|playlist| playlist.id.clone()).unwrap_or_else(|| PlaylistId::new(""))),
                )
            });

        let title = fl!(l10n(), if editing { Labels::EditorSceneTitleEdit } else { Labels::EditorSceneTitleNew });
        let dialog = adw::Dialog::builder().title(&title).content_width(420).build();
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
        let name_entry = Entry::new();
        name_entry.set_text(scene.name.as_str());
        name_entry.set_editable(!editing);
        grid.attach(&name_entry, 1, 0, 1, 1);

        // Content: playlists first, then rotations - one dropdown.
        let mut contents: Vec<SceneContent> = playlists.iter().map(|playlist| SceneContent::Playlist(playlist.id.clone())).collect();
        contents.extend(rotations.iter().map(|rotation| SceneContent::Rotation(rotation.name.clone())));
        let content_labels: Vec<String> = contents
            .iter()
            .map(|content| match content {
                SceneContent::Playlist(id) => format!("{}: {}", fl!(l10n(), Labels::FieldPlaylist), id),
                SceneContent::Rotation(name) => format!("{}: {}", fl!(l10n(), Labels::FieldRotation), name),
            })
            .collect();
        let content_refs: Vec<&str> = content_labels.iter().map(String::as_str).collect();
        let content_dropdown = DropDown::from_strings(&content_refs);
        content_dropdown.set_selected(index_of_contents(&contents, &scene.content));
        grid.attach(&field_label(Labels::FieldContent), 0, 1, 1, 1);
        grid.attach(&content_dropdown, 1, 1, 1, 1);

        // Orientation: seat sides + a free-degrees spin.
        let orientation_labels: Vec<String> = SEAT_SIDES
            .iter()
            .map(|side| seat_label(*side))
            .chain(std::iter::once(fl!(l10n(), Labels::OrientationDegrees)))
            .collect();
        let orientation_refs: Vec<&str> = orientation_labels.iter().map(String::as_str).collect();
        let orientation_dropdown = DropDown::from_strings(&orientation_refs);
        let degrees_spin = SpinButton::with_range(0.0, 360.0, 1.0);
        degrees_spin.set_value(Rotation::from(scene.orientation).degrees());
        match scene.orientation {
            SceneOrientation::Seat(seat) => match seat.anchor {
                TableAnchor::Side(side) => {
                    let index = SEAT_SIDES.iter().position(|entry| *entry == side).unwrap_or(0) as u32;
                    orientation_dropdown.set_selected(index);
                    degrees_spin.set_sensitive(false);
                }
                TableAnchor::Corner(_) => {
                    orientation_dropdown.set_selected(SEAT_SIDES.len() as u32);
                }
            },
            SceneOrientation::Degrees(_) => {
                orientation_dropdown.set_selected(SEAT_SIDES.len() as u32);
            }
        }
        let degrees_weak = degrees_spin.downgrade();
        orientation_dropdown.connect_selected_notify(move |dropdown| {
            if let Some(spin) = degrees_weak.upgrade() {
                spin.set_sensitive(dropdown.selected() as usize == SEAT_SIDES.len());
            }
        });
        let orientation_row = GtkBox::new(Orientation::Horizontal, 6);
        orientation_row.append(&orientation_dropdown);
        orientation_row.append(&degrees_spin);
        grid.attach(&field_label(Labels::FieldOrientation), 0, 2, 1, 1);
        grid.attach(&orientation_row, 1, 2, 1, 1);

        // Transition: kind dropdown + duration in milliseconds.
        let transition_labels: Vec<String> = TRANSITION_KINDS.iter().map(|kind| transition_label(*kind)).collect();
        let transition_refs: Vec<&str> = transition_labels.iter().map(String::as_str).collect();
        let transition_dropdown = DropDown::from_strings(&transition_refs);
        transition_dropdown.set_selected(index_of(TRANSITION_KINDS, &scene.transition.kind));
        let duration_spin = SpinButton::with_range(0.0, 30_000.0, 50.0);
        duration_spin.set_value(scene.transition.duration.as_millis() as f64);
        let transition_row = GtkBox::new(Orientation::Horizontal, 6);
        transition_row.append(&transition_dropdown);
        transition_row.append(&duration_spin);
        grid.attach(&field_label(Labels::FieldTransition), 0, 3, 1, 1);
        grid.attach(&transition_row, 1, 3, 1, 1);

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
        for (button, persist) in [(apply_button, false), (apply_save_button, true)] {
            let (state, dialog, contents) = (state.clone(), dialog.clone(), contents.clone());
            let (name_entry, content_dropdown, orientation_dropdown, degrees_spin, transition_dropdown, duration_spin) = (
                name_entry.clone(),
                content_dropdown.clone(),
                orientation_dropdown.clone(),
                degrees_spin.clone(),
                transition_dropdown.clone(),
                duration_spin.clone(),
            );
            button.connect_clicked(move |_| {
                match build_scene(
                    &name_entry.text(),
                    &contents,
                    &content_dropdown,
                    &orientation_dropdown,
                    &degrees_spin,
                    &transition_dropdown,
                    &duration_spin,
                ) {
                    Ok(draft) => {
                        let mut batch = vec![ClientRequest::UpsertScene(Box::new(draft))];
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

fn seat_label(side: TableSide) -> String {
    fl!(l10n(), side)
}

fn index_of_contents(contents: &[SceneContent], content: &SceneContent) -> u32 {
    contents.iter().position(|entry| entry == content).map(|index| index as u32).unwrap_or(0)
}

/// Reads the editor widgets into a draft scene - the pure mapping
/// behind the Apply buttons.
fn build_scene(
    name: &str,
    contents: &[SceneContent],
    content_dropdown: &DropDown,
    orientation_dropdown: &DropDown,
    degrees_spin: &SpinButton,
    transition_dropdown: &DropDown,
    duration_spin: &SpinButton,
) -> Result<Scene, GuiError> {
    if name.trim().is_empty() {
        return Err(GuiError::EmptyName);
    }
    let content = contents
        .get(content_dropdown.selected() as usize)
        .cloned()
        .unwrap_or_else(|| SceneContent::Playlist(PlaylistId::new("")));
    let orientation = if orientation_dropdown.selected() as usize == SEAT_SIDES.len() {
        SceneOrientation::Degrees(Rotation::from_degrees(degrees_spin.value()))
    } else {
        SceneOrientation::Seat(Seat::center(SEAT_SIDES[orientation_dropdown.selected() as usize]))
    };
    let mut draft = Scene::new(SceneId::new(name.trim()), SceneName::new(name.trim()), content);
    draft.orientation = orientation;
    draft.transition = Transition {
        kind: TRANSITION_KINDS
            .get(transition_dropdown.selected() as usize)
            .copied()
            .unwrap_or(TransitionKind::Crossfade),
        duration: TransitionDuration::from_millis(duration_spin.value() as u64),
    };
    Ok(draft)
}
