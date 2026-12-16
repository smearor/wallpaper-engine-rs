//! Item editor: modal window editing one `PlaylistItem` - the
//! source-specific fields, the optional duration and the loop flag.

use crate::error::GuiError;
use crate::error::show_error;
use crate::i18n::l10n;
use crate::labels::Labels;
use crate::views::PHOTO_BOOK_LAYERS;
use crate::views::index_of;
use crate::views::layer_label;
use crate::widgets::duration_row::DurationRow;
use gtk4::Box as GtkBox;
use gtk4::Button;
use gtk4::CheckButton;
use gtk4::DropDown;
use gtk4::Entry;
use gtk4::FileDialog;
use gtk4::FileFilter;
use gtk4::Grid;
use gtk4::Label;
use gtk4::Orientation;
use gtk4::Widget;
use gtk4::Window;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use smearor_commons_i18n::LabelI18nExt;
use smearor_commons_i18n::WithLabelI18nExt;
use smearor_commons_i18n::fl;
use std::rc::Rc;
use wallpaper_engine_client::model::ApplicationRef;
use wallpaper_engine_client::model::EffectName;
use wallpaper_engine_client::model::EffectParams;
use wallpaper_engine_client::model::ImagePath;
use wallpaper_engine_client::model::ItemDuration;
use wallpaper_engine_client::model::MenuRef;
use wallpaper_engine_client::model::PhotoBookFolder;
use wallpaper_engine_client::model::PhotoBookProfile;
use wallpaper_engine_client::model::PlaylistItem;
use wallpaper_engine_client::model::VideoPath;
use wallpaper_engine_client::model::WallpaperSource;

/// File suffixes offered by the video picker.
pub(crate) const VIDEO_SUFFIXES: &[&str] = &["mp4", "mkv", "webm", "mov", "avi", "m4v"];

/// File suffixes offered by the image picker.
pub(crate) const IMAGE_SUFFIXES: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "bmp", "svg"];

/// The modal playlist-item editor.
pub struct ItemEditor;

impl ItemEditor {
    /// Opens the editor for `item` (draft - may be a fresh item);
    /// `on_save` receives the edited copy on OK. `parent` may be a
    /// window or another presented dialog.
    pub fn open(parent: &impl IsA<Widget>, item: PlaylistItem, on_save: impl Fn(PlaylistItem) + 'static) {
        // The file dialog needs a real window - the dialog's root.
        let host = parent.root().and_then(|root| root.downcast::<Window>().ok());
        let title = fl!(l10n(), Labels::EditorItemTitle);
        let dialog = adw::Dialog::builder().title(&title).content_width(460).build();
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

        let source_state = build_source_fields(&grid, host.as_ref(), &item);

        grid.attach(&field_label(Labels::FieldDuration), 0, 1, 1, 1);
        let duration_row = DurationRow::new(item.duration);
        grid.attach(&duration_row.widget, 1, 1, 1, 1);

        grid.attach(&field_label(Labels::FieldLoop), 0, 2, 1, 1);
        let loop_check = CheckButton::new();
        loop_check.set_active(item.loop_item);
        loop_check.set_halign(gtk4::Align::Start);
        grid.attach(&loop_check, 1, 2, 1, 1);

        let buttons = GtkBox::new(Orientation::Horizontal, 6);
        buttons.set_halign(gtk4::Align::End);
        buttons.set_margin_top(8);
        let cancel_button = Button::with_label_i18n(l10n(), Labels::ActionCancel);
        let ok_button = Button::with_label_i18n(l10n(), Labels::ActionApply);
        ok_button.add_css_class("suggested-action");
        buttons.append(&cancel_button);
        buttons.append(&ok_button);
        root.append(&buttons);

        let dialog_weak = dialog.downgrade();
        cancel_button.connect_clicked(move |_| {
            if let Some(dialog) = dialog_weak.upgrade() {
                dialog.close();
            }
        });
        ok_button.connect_clicked({
            let source_state = source_state.clone();
            let item_id = item.id.clone();
            let dialog = dialog.clone();
            move |_| match build_item(item_id.clone(), &source_state, duration_row.value(), loop_check.is_active()) {
                Ok(edited) => {
                    on_save(edited);
                    dialog.close();
                }
                Err(error) => show_error(Some(&dialog), &error.localized()),
            }
        });
        dialog.present(Some(parent));
    }
}

fn field_label(key: impl smearor_commons_i18n::HasL10nKey) -> Label {
    let label = Label::new_i18n(l10n(), key);
    label.set_halign(gtk4::Align::End);
    label.add_css_class("dim-label");
    label
}

/// The editable state of the source fields - kept as widget handles
/// the Apply mapping reads back.
enum SourceFields {
    /// Video/image share the same row: path entry plus Browse.
    Path { entry: Entry, video: bool },
    /// Effect name plus free-form JSON parameters.
    Effect { name: Entry, params: Entry },
    /// Application reference plus argument line.
    Application { app: Entry, args: Entry },
    /// Photo-book profile/folder/layer.
    PhotoBook { profile: Entry, folder: Entry, layer: DropDown },
    /// Menu reference.
    Menu { menu: Entry },
}

fn build_source_fields(grid: &Grid, host: Option<&Window>, item: &PlaylistItem) -> Rc<SourceFields> {
    let fields = match &item.source {
        WallpaperSource::Video { path } => SourceFields::Path {
            entry: Entry::builder().text(path.to_string()).hexpand(true).build(),
            video: true,
        },
        WallpaperSource::Image { path } => SourceFields::Path {
            entry: Entry::builder().text(path.to_string()).hexpand(true).build(),
            video: false,
        },
        WallpaperSource::Effect { name, params } => {
            let params_text = if params.as_value().is_null() {
                String::new()
            } else {
                params.as_value().to_string()
            };
            SourceFields::Effect {
                name: Entry::builder().text(name.as_str()).hexpand(true).build(),
                params: Entry::builder().text(params_text).hexpand(true).build(),
            }
        }
        WallpaperSource::Application { app, args } => SourceFields::Application {
            app: Entry::builder().text(app.as_str()).hexpand(true).build(),
            args: Entry::builder().text(args.join(" ")).hexpand(true).build(),
        },
        WallpaperSource::PhotoBook { profile, image_folder, layer } => {
            let layer_labels: Vec<String> = PHOTO_BOOK_LAYERS.iter().map(|layer| layer_label(*layer)).collect();
            let layer_refs: Vec<&str> = layer_labels.iter().map(String::as_str).collect();
            let layer_dropdown = DropDown::from_strings(&layer_refs);
            layer_dropdown.set_selected(index_of(PHOTO_BOOK_LAYERS, layer));
            SourceFields::PhotoBook {
                profile: Entry::builder()
                    .text(profile.as_ref().map(|profile| profile.as_str()).unwrap_or(""))
                    .hexpand(true)
                    .build(),
                folder: Entry::builder()
                    .text(image_folder.as_ref().map(|folder| folder.to_string()).unwrap_or_default())
                    .hexpand(true)
                    .build(),
                layer: layer_dropdown,
            }
        }
        WallpaperSource::Menu { menu } => SourceFields::Menu {
            menu: Entry::builder().text(menu.as_str()).hexpand(true).build(),
        },
    };

    match &fields {
        SourceFields::Path { entry, video } => {
            grid.attach(&field_label(Labels::FieldPath), 0, 0, 1, 1);
            let row = GtkBox::new(Orientation::Horizontal, 6);
            row.append(entry);
            let browse_button = Button::with_label_i18n(l10n(), Labels::ActionBrowse);
            let (entry, host, suffixes) = (entry.clone(), host.cloned(), if *video { VIDEO_SUFFIXES } else { IMAGE_SUFFIXES });
            browse_button.connect_clicked(move |_| {
                let entry = entry.clone();
                pick_file(host.as_ref(), suffixes, move |path| entry.set_text(&path.to_string_lossy()));
            });
            row.append(&browse_button);
            grid.attach(&row, 1, 0, 1, 1);
        }
        SourceFields::Effect { name, params } => {
            grid.attach(&field_label(Labels::FieldEffect), 0, 0, 1, 1);
            let column = GtkBox::new(Orientation::Vertical, 6);
            column.append(name);
            params.set_placeholder_text(Some(&fl!(l10n(), Labels::FieldParamsPlaceholder)));
            column.append(params);
            grid.attach(&column, 1, 0, 1, 1);
        }
        SourceFields::Application { app, args } => {
            grid.attach(&field_label(Labels::FieldApp), 0, 0, 1, 1);
            let column = GtkBox::new(Orientation::Vertical, 6);
            column.append(app);
            args.set_placeholder_text(Some(&fl!(l10n(), Labels::FieldArgsPlaceholder)));
            column.append(args);
            grid.attach(&column, 1, 0, 1, 1);
        }
        SourceFields::PhotoBook { profile, folder, layer } => {
            grid.attach(&field_label(Labels::FieldProfile), 0, 0, 1, 1);
            let column = GtkBox::new(Orientation::Vertical, 6);
            profile.set_placeholder_text(Some(&fl!(l10n(), Labels::FieldProfilePlaceholder)));
            column.append(profile);
            folder.set_placeholder_text(Some(&fl!(l10n(), Labels::FieldFolderPlaceholder)));
            column.append(folder);
            column.append(layer);
            grid.attach(&column, 1, 0, 1, 1);
        }
        SourceFields::Menu { menu } => {
            grid.attach(&field_label(Labels::FieldMenu), 0, 0, 1, 1);
            grid.attach(menu, 1, 0, 1, 1);
        }
    }
    Rc::new(fields)
}

/// Opens a file dialog filtered to `suffixes` and reports the
/// chosen path to `on_path`.
pub(crate) fn pick_file(window: Option<&Window>, suffixes: &[&str], on_path: impl Fn(std::path::PathBuf) + 'static) {
    let filter = FileFilter::new();
    for suffix in suffixes {
        filter.add_suffix(suffix);
    }
    let filters = gio::ListStore::new::<FileFilter>();
    filters.append(&filter);
    let dialog = FileDialog::builder().filters(&filters).build();
    let window = window.cloned();
    glib::spawn_future_local(async move {
        if let Ok(file) = dialog.open_future(window.as_ref()).await
            && let Some(path) = file.path()
        {
            on_path(path);
        }
    });
}

/// Reads the editor fields into an updated item - the pure mapping
/// behind the OK button.
fn build_item(
    id: wallpaper_engine_client::model::WallpaperId,
    fields: &SourceFields,
    duration: Option<ItemDuration>,
    loop_item: bool,
) -> Result<PlaylistItem, GuiError> {
    let source = match fields {
        SourceFields::Path { entry, video } => {
            if *video {
                WallpaperSource::Video {
                    path: VideoPath::new(entry.text().trim()),
                }
            } else {
                WallpaperSource::Image {
                    path: ImagePath::new(entry.text().trim()),
                }
            }
        }
        SourceFields::Effect { name, params } => {
            let text = params.text();
            let value = if text.trim().is_empty() {
                serde_json::Value::Null
            } else {
                serde_json::from_str(text.trim()).map_err(|_| GuiError::InvalidParams)?
            };
            WallpaperSource::Effect {
                name: EffectName::new(name.text().trim()),
                params: EffectParams::new(value),
            }
        }
        SourceFields::Application { app, args } => WallpaperSource::Application {
            app: ApplicationRef::new(app.text().trim()),
            args: args.text().split_whitespace().map(str::to_string).collect(),
        },
        SourceFields::PhotoBook { profile, folder, layer } => {
            let profile_text = profile.text();
            let folder_text = folder.text();
            WallpaperSource::PhotoBook {
                profile: (!profile_text.trim().is_empty()).then(|| PhotoBookProfile::new(profile_text.trim())),
                image_folder: (!folder_text.trim().is_empty()).then(|| PhotoBookFolder::new(folder_text.trim())),
                layer: PHOTO_BOOK_LAYERS.get(layer.selected() as usize).copied().flatten(),
            }
        }
        SourceFields::Menu { menu } => WallpaperSource::Menu {
            menu: MenuRef::new(menu.text().trim()),
        },
    };
    Ok(PlaylistItem {
        id,
        source,
        duration,
        loop_item,
    })
}
