use crate::generation_counter::GenerationCounter;
use crate::pending_item::PendingItem;
use gdk::Paintable;
use gtk4::Align;
use gtk4::ContentFit;
use gtk4::Picture;
use gtk4::Stack;
use gtk4::StackTransitionType;
use gtk4::Widget;
use gtk4::gdk;
use gtk4::prelude::*;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use wallpaper_engine_model::FitMode;
use wallpaper_engine_model::Transition;
use wallpaper_engine_model::TransitionKind;

/// The item compositing layer: a `gtk4::Stack` whose native
/// transition types play the wallpaper transitions on the GPU.
///
/// `show` stages the new item's content widget (a `Picture` for
/// image/video sources, a `GLArea` for effects) and lets the
/// stack's transition mechanism blend old and new; `None` is a
/// hard cut (duration 0). `Fade` plays in two phases through a
/// black page - out for half the duration, in for the other half.
/// `Slide` and `Rotate` map onto the stack's directional
/// transitions; `Zoom` falls back to crossfade (the stack has no
/// zoom transition).
pub struct TransitionLayer {
    /// The compositing stack - the rotation host's content widget.
    stack: Stack,
    /// The deferred second half of a `Fade` transition.
    pending: RefCell<Option<Rc<PendingItem>>>,
    /// Liveness token: a new `show` invalidates in-flight callbacks.
    generation: Cell<GenerationCounter>,
}

impl TransitionLayer {
    /// Creates the compositing stack.
    pub fn create() -> Rc<Self> {
        let layer = Rc::new(Self {
            stack: Stack::new(),
            pending: RefCell::new(None),
            generation: Cell::new(GenerationCounter::ZERO),
        });
        layer.stack.set_hexpand(true);
        layer.stack.set_vexpand(true);
        let weak = Rc::downgrade(&layer);
        layer.stack.connect_notify_local(Some("transition-running"), move |stack, _| {
            let Some(layer) = weak.upgrade() else { return };
            if !stack.is_transition_running() {
                layer.on_transition_done(stack);
            }
        });
        layer
    }

    /// The stack widget (hosted by the rotation container).
    pub fn widget(&self) -> &Stack {
        &self.stack
    }

    /// Shows `paintable` with `fit`, transitioning per `transition`.
    pub fn show(&self, paintable: &Paintable, fit: FitMode, transition: &Transition) {
        self.show_widget(&picture_for(paintable, fit).upcast(), transition);
    }

    /// Shows an arbitrary content `widget` (the `GLArea` of an
    /// effect renderer), transitioning per `transition`.
    pub fn show_widget(&self, widget: &Widget, transition: &Transition) {
        let mut generation = self.generation.get();
        generation.increment();
        self.generation.set(generation);
        self.pending.take();
        let duration = transition.as_duration();
        match transition.kind {
            TransitionKind::Fade if !duration.is_zero() => self.fade_to_black(widget.clone(), duration),
            kind => self.push(widget, StackTransitionType::from(kind), duration),
        }
    }

    /// Stages `widget` with `transition_type` for `duration`.
    fn push(&self, widget: &Widget, transition_type: StackTransitionType, duration: Duration) {
        self.stack.set_transition_type(transition_type);
        self.stack.set_transition_duration(to_millis(duration));
        self.stack.add_child(widget);
        self.stack.set_visible_child(widget);
    }

    /// Fade phase 1: crossfade the current page to a black page for
    /// half the duration; `on_transition_done` plays phase 2.
    fn fade_to_black(&self, widget: Widget, duration: Duration) {
        let black = Picture::new();
        black.set_halign(Align::Fill);
        black.set_valign(Align::Fill);
        black.set_hexpand(true);
        black.set_vexpand(true);
        black.add_css_class("wallpaper-black");
        let fade_out = duration / 2;
        *self.pending.borrow_mut() = Some(Rc::new(PendingItem {
            widget,
            duration: duration - fade_out,
            generation: self.generation.get(),
        }));
        self.push(&black.upcast(), StackTransitionType::Crossfade, fade_out);
    }

    /// Transition finished: continue a pending `Fade` phase 2 or
    /// prune retired pages so at most two children stay.
    fn on_transition_done(&self, stack: &Stack) {
        if let Some(pending) = self.pending.borrow_mut().take()
            && pending.generation == self.generation.get()
        {
            self.push(&pending.widget.clone(), StackTransitionType::Crossfade, pending.duration);
            return;
        }
        let mut child = stack.first_child();
        while let Some(widget) = child {
            let next = widget.next_sibling();
            if stack.visible_child().is_none_or(|visible| widget != visible) {
                stack.remove(&widget);
            }
            child = next;
        }
    }
}

/// Milliseconds for the stack's `transition-duration` (saturated at
/// `u32::MAX`).
fn to_millis(duration: Duration) -> u32 {
    u32::try_from(duration.as_millis()).unwrap_or(u32::MAX)
}

/// A fullscreen picture for `paintable` at `fit`.
fn picture_for(paintable: &Paintable, fit: FitMode) -> Picture {
    let picture = Picture::for_paintable(paintable);
    picture.set_content_fit(ContentFit::from(fit));
    picture.set_halign(Align::Fill);
    picture.set_valign(Align::Fill);
    picture.set_hexpand(true);
    picture.set_vexpand(true);
    picture
}
