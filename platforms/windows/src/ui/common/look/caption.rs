//! The window's title bar in the colour of the window, so that the two read as one.
//!
//! The title bar stays Windows' own: dragging, double-clicking, snapping and the snap
//! layouts over the maximize button all work without a line here. Windows 10 has no
//! such colours and ignores the request; its plain light or dark title bar stays.

use slint::{Color, ComponentHandle, Weak};
use windows::Win32::Foundation::{COLORREF, HWND};
use windows::Win32::Graphics::Dwm::{
    DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWINDOWATTRIBUTE, DwmSetWindowAttribute,
};

use crate::ui::common::place;
use crate::{Look, SettingsWindow};

/// Colour the title bar of `window`, now and whenever Windows switches between light
/// and dark. Call right after `show()`; it waits for the event-loop turn that creates
/// the native window.
pub(crate) fn tint(window: &SettingsWindow) {
    let weak = window.as_weak();
    window.on_look_changed(move || apply(&weak));
    let weak = window.as_weak();
    let _ = slint::invoke_from_event_loop(move || apply(&weak));
}

fn apply(window: &Weak<SettingsWindow>) {
    let Some(window) = window.upgrade() else {
        return;
    };
    let Some(hwnd) = place::hwnd(window.window()) else {
        return;
    };
    let look = window.global::<Look>();
    set(hwnd, DWMWA_CAPTION_COLOR, look.get_base());
    set(hwnd, DWMWA_TEXT_COLOR, look.get_muted());
}

fn set(hwnd: HWND, attribute: DWMWINDOWATTRIBUTE, color: Color) {
    let color = colorref(color);
    // SAFETY: `hwnd` is the live window Slint just handed out, and `color` is the
    // COLORREF both attributes take. An error only means the default colour stays.
    let _ = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            attribute,
            std::ptr::from_ref(&color).cast(),
            size_of::<COLORREF>() as u32,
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
