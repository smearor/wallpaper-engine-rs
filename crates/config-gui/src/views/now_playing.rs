//! Status view: live playback state and transport controls.

use crate::client_state::BridgeEvent;
use crate::client_state::ClientRequest;
use crate::client_state::ClientState;
use crate::i18n::l10n;
use crate::labels::Labels;
use crate::views::FIT_MODES;
use crate::views::TRANSITION_KINDS;
use crate::views::describe_source;
use crate::views::fit_mode_label;
use crate::views::index_of;
use crate::views::transition_label;
use gtk4::Box as GtkBox;
use gtk4::Button;
use gtk4::CheckButton;
use gtk4::DropDown;
use gtk4::Grid;
use gtk4::Label;
use gtk4::Orientation;
use gtk4::Scale;
use gtk4::prelude::*;
use smearor_commons_i18n::LabelI18nExt;
use smearor_commons_i18n::SetLabelI18nExt;
use smearor_commons_i18n::WidgetI18nExt;
use smearor_commons_i18n::WithLabelI18nExt;
use smearor_commons_i18n::fl;
use std::cell::Cell;
use std::rc::Rc;
use wallpaper_engine_client::Snapshot;
use wallpaper_engine_client::model::LifecycleState;
use wallpaper_engine_client::model::PlaybackState;
use wallpaper_engine_client::model::Volume;

/// The live-status page: current scene/playlist/item, transport
/// controls, volume, visibility and suspend/resume.
pub struct NowPlayingView {
    /// The page widget mounted into the app stack.
    pub widget: GtkBox,
    scene_label: Label,
    playlist_label: Label,
    item_label: Label,
    playback_label: Label,
    lifecycle_label: Label,
    play_pause: Button,
    suspend_resume: Button,
    visible_check: CheckButton,
    volume_scale: Scale,
    fit_dropdown: DropDown,
    transition_dropdown: DropDown,
    // Programmatic widget updates must not echo commands back to the
    // daemon - guarded while a snapshot is applied to the controls.
    updating: Cell<bool>,
    controls: Vec<gtk4::Widget>,
}

impl NowPlayingView {
    /// Builds the view and registers its `stateChanged` listener.
    pub fn new(state: Rc<ClientState>) -> Rc<Self> {
        let widget = GtkBox::new(Orientation::Vertical, 12);
        widget.set_margin_top(18);
        widget.set_margin_bottom(18);
        widget.set_margin_start(18);
        widget.set_margin_end(18);

        let grid = Grid::new();
        grid.set_row_spacing(6);
        grid.set_column_spacing(18);
        let fields = [
            fl!(l10n(), Labels::LabelScene),
            fl!(l10n(), Labels::LabelPlaylist),
            fl!(l10n(), Labels::LabelItem),
            fl!(l10n(), Labels::LabelPlayback),
            fl!(l10n(), Labels::LabelLifecycle),
        ];
        let mut value_labels = Vec::new();
        for (row, field) in fields.iter().enumerate() {
            let key_label = Label::new(Some(field));
            key_label.set_halign(gtk4::Align::Start);
            key_label.add_css_class("dim-label");
            let value_label = Label::new(Some("—"));
            value_label.set_halign(gtk4::Align::Start);
            grid.attach(&key_label, 0, row as i32, 1, 1);
            grid.attach(&value_label, 1, row as i32, 1, 1);
            value_labels.push(value_label);
        }
        widget.append(&grid);

        let transport = GtkBox::new(Orientation::Horizontal, 6);
        transport.set_halign(gtk4::Align::Center);
        let previous = Button::from_icon_name("media-skip-backward-symbolic");
        previous.set_tooltip_i18n(l10n(), Labels::ControlPrevious);
        let play_pause = Button::from_icon_name("media-playback-start-symbolic");
        let stop = Button::from_icon_name("media-playback-stop-symbolic");
        stop.set_tooltip_i18n(l10n(), Labels::ControlStop);
        let next = Button::from_icon_name("media-skip-forward-symbolic");
        next.set_tooltip_i18n(l10n(), Labels::ControlNext);
        transport.append(&previous);
        transport.append(&play_pause);
        transport.append(&stop);
        transport.append(&next);
        widget.append(&transport);

        let volume_row = GtkBox::new(Orientation::Horizontal, 6);
        volume_row.append(&Label::new_i18n(l10n(), Labels::LabelVolume));
        let volume_scale = Scale::with_range(Orientation::Horizontal, 0.0, 1.0, 0.05);
        volume_scale.set_hexpand(true);
        volume_scale.set_draw_value(true);
        volume_row.append(&volume_scale);
        widget.append(&volume_row);

        let toggles = GtkBox::new(Orientation::Horizontal, 12);
        toggles.set_halign(gtk4::Align::Center);
        let visible_check = CheckButton::with_label_i18n(l10n(), Labels::LabelVisible);
        let suspend_resume = Button::with_label_i18n(l10n(), Labels::ControlSuspend);
        toggles.append(&visible_check);
        toggles.append(&suspend_resume);
        widget.append(&toggles);

        let fit_labels: Vec<String> = FIT_MODES.iter().map(|mode| fit_mode_label(*mode)).collect();
        let fit_refs: Vec<&str> = fit_labels.iter().map(String::as_str).collect();
        let fit_dropdown = DropDown::from_strings(&fit_refs);
        let fit_row = GtkBox::new(Orientation::Horizontal, 6);
        fit_row.append(&Label::new_i18n(l10n(), Labels::LabelFit));
        fit_row.append(&fit_dropdown);
        widget.append(&fit_row);

        let transition_labels: Vec<String> = TRANSITION_KINDS.iter().map(|kind| transition_label(*kind)).collect();
        let transition_refs: Vec<&str> = transition_labels.iter().map(String::as_str).collect();
        let transition_dropdown = DropDown::from_strings(&transition_refs);
        let transition_row = GtkBox::new(Orientation::Horizontal, 6);
        transition_row.append(&Label::new_i18n(l10n(), Labels::FieldTransition));
        transition_row.append(&transition_dropdown);
        widget.append(&transition_row);

        let view = Rc::new(Self {
            widget,
            scene_label: value_labels[0].clone(),
            playlist_label: value_labels[1].clone(),
            item_label: value_labels[2].clone(),
            playback_label: value_labels[3].clone(),
            lifecycle_label: value_labels[4].clone(),
            play_pause: play_pause.clone(),
            suspend_resume: suspend_resume.clone(),
            visible_check: visible_check.clone(),
            volume_scale: volume_scale.clone(),
            fit_dropdown: fit_dropdown.clone(),
            transition_dropdown: transition_dropdown.clone(),
            updating: Cell::new(false),
            controls: vec![
                previous.clone().upcast(),
                play_pause.clone().upcast(),
                stop.clone().upcast(),
                next.clone().upcast(),
                volume_scale.clone().upcast(),
                visible_check.clone().upcast(),
                suspend_resume.clone().upcast(),
                fit_dropdown.clone().upcast(),
                transition_dropdown.clone().upcast(),
            ],
        });

        previous.connect_clicked({
            let state = state.clone();
            move |_| state.send(ClientRequest::Previous)
        });
        play_pause.connect_clicked({
            let state = state.clone();
            move |_| {
                let playing = state.with_snapshot(|snapshot| snapshot.playback == PlaybackState::Playing).unwrap_or(false);
                state.send(if playing { ClientRequest::Pause } else { ClientRequest::Play });
            }
        });
        stop.connect_clicked({
            let state = state.clone();
            move |_| state.send(ClientRequest::Stop)
        });
        next.connect_clicked({
            let state = state.clone();
            move |_| state.send(ClientRequest::Next)
        });
        volume_scale.connect_value_changed({
            let (state, view_weak) = (state.clone(), Rc::downgrade(&view));
            move |scale| {
                if let Some(view) = view_weak.upgrade()
                    && !view.updating.get()
                {
                    state.send(ClientRequest::SetVolume(Volume::new(scale.value() as f32)));
                }
            }
        });
        visible_check.connect_toggled({
            let (state, view_weak) = (state.clone(), Rc::downgrade(&view));
            move |check| {
                if let Some(view) = view_weak.upgrade()
                    && !view.updating.get()
                {
                    state.send(ClientRequest::SetVisible(check.is_active()));
                }
            }
        });
        fit_dropdown.connect_selected_notify({
            let (state, view_weak) = (state.clone(), Rc::downgrade(&view));
            move |dropdown| {
                if let Some(view) = view_weak.upgrade()
                    && !view.updating.get()
                    && let Some(fit) = FIT_MODES.get(dropdown.selected() as usize)
                {
                    state.send(ClientRequest::SetFitMode(*fit));
                }
            }
        });
        transition_dropdown.connect_selected_notify({
            let (state, view_weak) = (state.clone(), Rc::downgrade(&view));
            move |dropdown| {
                if let Some(view) = view_weak.upgrade()
                    && !view.updating.get()
                    && let Some(kind) = TRANSITION_KINDS.get(dropdown.selected() as usize)
                {
                    state.send(ClientRequest::SetTransition(*kind));
                }
            }
        });
        suspend_resume.connect_clicked({
            let state = state.clone();
            move |_| {
                let suspended = state.with_snapshot(|snapshot| snapshot.lifecycle == LifecycleState::Suspended).unwrap_or(false);
                state.send(if suspended { ClientRequest::Resume } else { ClientRequest::Suspend });
            }
        });

        let view_weak = Rc::downgrade(&view);
        state.listen(move |event| {
            let Some(view) = view_weak.upgrade() else {
                return;
            };
            match event {
                BridgeEvent::Snapshot(snapshot) => view.apply_snapshot(snapshot),
                BridgeEvent::Disconnected => view.set_controls_sensitive(false),
                _ => {}
            }
        });
        view.set_controls_sensitive(false);
        view
    }

    fn set_controls_sensitive(&self, sensitive: bool) {
        for control in &self.controls {
            control.set_sensitive(sensitive);
        }
    }

    fn apply_snapshot(&self, snapshot: &Snapshot) {
        self.updating.set(true);
        self.scene_label.set_text(snapshot.active_scene.as_str());
        let playlist_text = snapshot
            .active_playlist
            .as_ref()
            .map(|id| id.as_str().to_string())
            .unwrap_or_else(|| "—".to_string());
        self.playlist_label.set_text(&playlist_text);
        let item_text = snapshot
            .current_item
            .as_ref()
            .map(|item| describe_source(&item.source))
            .unwrap_or_else(|| "—".to_string());
        self.item_label.set_text(&item_text);
        self.playback_label.set_text(&playback_label(snapshot.playback));
        self.lifecycle_label.set_text(&lifecycle_label(snapshot.lifecycle));
        self.play_pause.set_icon_name(if snapshot.playback == PlaybackState::Playing {
            "media-playback-pause-symbolic"
        } else {
            "media-playback-start-symbolic"
        });
        self.suspend_resume.set_label_i18n(
            l10n(),
            if snapshot.lifecycle == LifecycleState::Suspended {
                Labels::ControlResume
            } else {
                Labels::ControlSuspend
            },
        );
        self.visible_check.set_active(snapshot.visible);
        self.volume_scale.set_value(f64::from(snapshot.volume.get()));
        self.fit_dropdown.set_selected(index_of(FIT_MODES, &snapshot.fit_mode));
        self.transition_dropdown.set_selected(index_of(TRANSITION_KINDS, &snapshot.transition.kind));
        self.updating.set(false);
        self.set_controls_sensitive(true);
    }
}

/// Localized playback-state label.
pub(crate) fn playback_label(state: PlaybackState) -> String {
    fl!(l10n(), state)
}

/// Localized lifecycle-state label.
pub(crate) fn lifecycle_label(state: LifecycleState) -> String {
    fl!(l10n(), state)
}
