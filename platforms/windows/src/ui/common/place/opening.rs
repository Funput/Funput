//! The windows that open centred, and the size each opens at.
//!
//! The size comes from each window's `.slint` file, through its `open-width` and
//! `open-height` properties, so it is written down in one place only.

use slint::ComponentHandle;

use crate::{ConvertWindow, OnboardingWindow, SettingsWindow};

/// A window [`super::center_on_open`] can centre before it exists.
pub(crate) trait Opening: ComponentHandle + 'static {
    /// The size it opens at, in logical pixels.
    fn open_size(&self) -> (f32, f32);
}

impl Opening for SettingsWindow {
    fn open_size(&self) -> (f32, f32) {
        (self.get_open_width(), self.get_open_height())
    }
}

impl Opening for ConvertWindow {
    fn open_size(&self) -> (f32, f32) {
        (self.get_open_width(), self.get_open_height())
    }
}

/// Opens smaller only by its own `scale`; see [`super::shrink_to_fit`].
impl Opening for OnboardingWindow {
    fn open_size(&self) -> (f32, f32) {
        let scale = self.get_scale();
        (
            self.get_open_width() * scale,
            self.get_open_height() * scale,
        )
    }
}
