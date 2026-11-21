use crate::rotation_host::RotationHost;
use crate::transition_layer::TransitionLayer;
use gtk4::ApplicationWindow;
use std::rc::Rc;

/// The live rendering surface: window plus the rotation/content
/// widget tree underneath it.
///
/// Owned as a unit so `Suspended` teardown can destroy the whole
/// surface state at once; on `Resume` a fresh `SurfaceState` is
/// built from the snapshot.
pub struct SurfaceState {
    /// The layer-shell (or fallback) window.
    pub window: ApplicationWindow,
    /// The rotation container hosting the content.
    pub rotation: RotationHost,
    /// The item compositing stack.
    pub content: Rc<TransitionLayer>,
}
