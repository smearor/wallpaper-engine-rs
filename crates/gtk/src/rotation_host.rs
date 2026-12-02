use smearor_commons_geometry::Rotation;
use smearor_wrot_rotation::RotationWidget;
use smearor_wrot_rotation::SmearorRotation;
use wallpaper_engine_model::SceneOrientation;

/// The `RotationWidget` container that hosts the content stack.
///
/// Maps `SceneOrientation` onto the widget's domain rotation: a
/// `Seat` binding resolves through `TableSide::to_quarter_turn`
/// (commons-layout - quarter turns for edge seats, diagonal eighth turns for corner seats), free `Degrees` pass through as `Rotation`.
/// Orientation changes go through
/// `RotationWidget::set_rotation_with_animation` - the three-phase
/// rotate/zoom is built into the widget.
pub struct RotationHost {
    widget: RotationWidget,
}

impl RotationHost {
    /// Creates the host with `orientation` applied immediately.
    pub fn new(orientation: SceneOrientation) -> Self {
        Self {
            widget: RotationWidget::new(SmearorRotation(Rotation::from(orientation)))
                .with_gesture_rotation_enabled(false)
                .with_fill_enabled(true),
        }
    }

    /// The hosted widget (added as the window's child).
    pub fn widget(&self) -> &RotationWidget {
        &self.widget
    }

    /// Applies `orientation` with the widget's rotation animation.
    pub fn set_orientation(&self, orientation: SceneOrientation) {
        self.widget.set_rotation_with_animation(Rotation::from(orientation).to_rotation_rad());
    }
}
