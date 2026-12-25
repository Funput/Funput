//! The icons Windows shows for a window: title bar, taskbar, Alt+Tab.
//!
//! Slint gives Windows a single image, and Windows shrinks it to each of those
//! sizes with hardly any smoothing, which left the title bar's icon jagged (#802).
//! The executable's `icon.ico` has a frame drawn for every size, and a frame of the
//! right size is shown as it is, so the windows take their icons from there. The
//! `icon:` in each `.slint` file is what shows if that fails.

use slint::ComponentHandle;
use slint::winit_030::winit::dpi::PhysicalSize;
use slint::winit_030::winit::event::WindowEvent;
use slint::winit_030::winit::platform::windows::{IconExtWindows, WindowExtWindows};
use slint::winit_030::winit::window::Icon;
use slint::winit_030::{EventResult, WinitWindowAccessor};
use windows::Win32::UI::HiDpi::GetSystemMetricsForDpi;
use windows::Win32::UI::WindowsAndMessaging::{SM_CXSMICON, USER_DEFAULT_SCREEN_DPI};

/// `icon.ico` in the executable: the id `winresource` gives an icon by default.
const RESOURCE: u16 = 1;

/// The icon on a taskbar button at 100 %. No system metric says so: `SM_CXICON`, the
/// usual size for a window's big icon, is 32, which the taskbar then shrinks to this.
const TASKBAR_PX: u32 = 24;

/// Set the icons of `component`'s window for the monitor it opens on. Call right
/// after `show()`; it waits for the event-loop turn that creates the native window.
pub(crate) fn set_icon<C: ComponentHandle + 'static>(component: &C) {
    let weak = component.as_weak();
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(component) = weak.upgrade() {
            apply(component.window(), None);
        }
    });
}

/// [`set_icon`], and again each time the window reaches a monitor with another scale.
///
/// Uses the one event filter a window has, so a window with a filter of its own
/// calls [`set_icon`] instead, and [`follow_monitor`] from the filter.
pub(crate) fn set_icon_per_monitor<C: ComponentHandle + 'static>(component: &C) {
    set_icon(component);
    component.window().on_winit_window_event(|window, event| {
        follow_monitor(window, event);
        EventResult::Propagate
    });
}

/// Set the icons again if `event` is `window` reaching a monitor with another scale.
pub(crate) fn follow_monitor(window: &slint::Window, event: &WindowEvent) {
    if let WindowEvent::ScaleFactorChanged { scale_factor, .. } = event {
        apply(window, Some(*scale_factor));
    }
}

/// Set both icons for `scale`, or for the scale the window has now.
///
/// The title bar's goes last: the taskbar takes up a new icon of its own only once
/// that one changes.
fn apply(window: &slint::Window, scale: Option<f64>) {
    window.with_winit_window(|native| {
        let scale = scale.unwrap_or_else(|| native.scale_factor());
        let dpi = (scale * f64::from(USER_DEFAULT_SCREEN_DPI)).round() as u32;
        if let Some(icon) = frame(taskbar_px(dpi)) {
            native.set_taskbar_icon(Some(icon));
        }
        if let Some(icon) = frame(title_bar_px(dpi)) {
            native.set_window_icon(Some(icon));
        }
    });
}

fn title_bar_px(dpi: u32) -> u32 {
    // SAFETY: plain metric lookup.
    unsafe { GetSystemMetricsForDpi(SM_CXSMICON, dpi) }.unsigned_abs()
}

fn taskbar_px(dpi: u32) -> u32 {
    (TASKBAR_PX * dpi).div_ceil(USER_DEFAULT_SCREEN_DPI)
}

/// The frame `px` pixels wide, or the next larger one shrunk to that.
fn frame(px: u32) -> Option<Icon> {
    Icon::from_resource(RESOURCE, Some(PhysicalSize::new(px, px))).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_follow_the_scale() {
        // Each of these is a frame of icon.ico; see the tests of `tray::glyph`.
        let sizes = |scale| {
            let dpi = USER_DEFAULT_SCREEN_DPI * scale / 100;
            (title_bar_px(dpi), taskbar_px(dpi))
        };
        assert_eq!(sizes(100), (16, 24));
        assert_eq!(sizes(125), (20, 30));
        assert_eq!(sizes(150), (24, 36));
        assert_eq!(sizes(200), (32, 48));
        assert_eq!(sizes(300), (48, 72));
    }

    /// The test executable embeds the same resources as `Funput.exe`.
    #[test]
    fn the_executable_carries_the_icon_under_this_id() {
        assert!(frame(16).is_some());
    }
}
