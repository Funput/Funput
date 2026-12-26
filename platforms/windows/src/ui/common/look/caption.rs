//! The window's title bar in the colour of the window, so that the two read as one.
//!
//! The title bar stays Windows' own: dragging, double-clicking, snapping and the snap
//! layouts over the maximize button all work without a line here. Windows 10 has no
//! such colours and ignores the request; its plain light or dark title bar stays.

use slint::{Color, ComponentHandle, Weak};
use windows::Win32::Foundation::{COLORREF, HWND};
use windows::Win32::Graphics::Dwm::{
    DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWINDOWATTRIBUTE,
    DwmSetWindowAttribute,
};
use windows::core::BOOL;

use crate::ui::common::place;
use crate::{ConvertWindow, Look, OnboardingWindow, SettingsWindow};

/// A window whose title bar is painted. It says when to paint it again through its
/// `look-changed` callback.
pub(crate) trait Captioned: ComponentHandle + 'static {
    fn on_look_changed(&self, paint: impl Fn() + 'static);
    fn caption(&self) -> Caption;
}

/// The colours of a title bar.
pub(crate) struct Caption {
    back: Color,
    text: Color,
    /// Dark in a light Windows too: the buttons on it have to stay light.
    always_dark: bool,
}

impl Caption {
    /// Over a picture of the bay, whose sky goes on into the title bar.
    fn on_a_sky(sky: Color) -> Self {
        Self {
            back: sky,
            text: Color::from_rgb_u8(0xe9, 0xe6, 0xf5),
            always_dark: true,
        }
    }
}

impl Captioned for SettingsWindow {
    fn on_look_changed(&self, paint: impl Fn() + 'static) {
        self.on_look_changed(paint);
    }

    fn caption(&self) -> Caption {
        let look = self.global::<Look>();
        Caption {
            back: look.get_base(),
            text: look.get_muted(),
            always_dark: false,
        }
    }
}

impl Captioned for OnboardingWindow {
    fn on_look_changed(&self, paint: impl Fn() + 'static) {
        self.on_look_changed(paint);
    }

    fn caption(&self) -> Caption {
        Caption::on_a_sky(self.get_sky())
    }
}

impl Captioned for ConvertWindow {
    fn on_look_changed(&self, paint: impl Fn() + 'static) {
        self.on_look_changed(paint);
    }

    fn caption(&self) -> Caption {
        Caption::on_a_sky(self.get_sky())
    }
}

/// Colour the title bar of `window`, now and whenever its colour changes. Call right
/// after `show()`; it waits for the event-loop turn that creates the native window.
pub(crate) fn tint<C: Captioned>(window: &C) {
    let weak = window.as_weak();
    window.on_look_changed(move || apply(&weak));
    let weak = window.as_weak();
    let _ = slint::invoke_from_event_loop(move || apply(&weak));
}

fn apply<C: Captioned>(window: &Weak<C>) {
    let Some(window) = window.upgrade() else {
        return;
    };
    let Some(hwnd) = place::hwnd(window.window()) else {
        return;
    };
    let caption = window.caption();
    set(hwnd, DWMWA_CAPTION_COLOR, &colorref(caption.back));
    set(hwnd, DWMWA_TEXT_COLOR, &colorref(caption.text));
    if caption.always_dark {
        set(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &BOOL::from(true));
    }
}

/// `value` is of the type that `attribute` takes.
fn set<T>(hwnd: HWND, attribute: DWMWINDOWATTRIBUTE, value: &T) {
    // SAFETY: `hwnd` is the live window Slint just handed out, and `value` is read for
    // no more than its size. An error only means that the default stays.
    let _ = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            attribute,
            std::ptr::from_ref(value).cast(),
            size_of::<T>() as u32,
        )
    };
}

/// Windows writes a colour as `0x00BBGGRR`.
fn colorref(color: Color) -> COLORREF {
    let [red, green, blue] = [color.red(), color.green(), color.blue()].map(u32::from);
    COLORREF(red | green << 8 | blue << 16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_is_written_blue_first() {
        assert_eq!(
            colorref(Color::from_rgb_u8(0x11, 0x22, 0x33)).0,
            0x0033_2211
        );
    }
}
