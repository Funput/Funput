//! The windows that open centred, and the size each opens at.
//!
//! The size comes from each window's `.slint` file, through its `open-width` and
//! `open-height` properties, so it is written down in one place only.

use slint::ComponentHandle;

use crate::{ConvertWindow, SettingsWindow};

/// A window [`super::center_on_open`] can centre before it exists.
pub(crate) trait Opening: ComponentHandle + 'static {
    /// `false` for a window with a fixed `width` and `height` in its `.slint`
    /// file: winit then gives it no resize frame.
    const RESIZABLE: bool;

    /// The size it opens at, in logical pixels.
    fn open_size(&self) -> (f32, f32);
}

impl Opening for SettingsWindow {
    const RESIZABLE: bool = false;

    fn open_size(&self) -> (f32, f32) {
        (self.get_open_width(), self.get_open_height())
    }
}

impl Opening for ConvertWindow {
    const RESIZABLE: bool = true;

    fn open_size(&self) -> (f32, f32) {
        (self.get_open_width(), self.get_open_height())
    }
}
