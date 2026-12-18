//! How big a window will be, frame included, before it exists to be measured.
//!
//! Slint sizes the content from its logical size and the monitor's scale. Windows
//! adds the frame winit asked for, drawn at the monitor's DPI.

use windows::Win32::Foundation::RECT;
use windows::Win32::UI::HiDpi::AdjustWindowRectExForDpi;
use windows::Win32::UI::WindowsAndMessaging::{
    WINDOW_STYLE, WS_BORDER, WS_CAPTION, WS_CLIPSIBLINGS, WS_EX_WINDOWEDGE, WS_MAXIMIZEBOX,
    WS_MINIMIZEBOX, WS_SIZEBOX, WS_SYSMENU,
};

/// Outer size in physical pixels, frame included, of a window whose content is
/// `width` x `height` logical pixels drawn at `scale`, framed at `dpi`.
///
/// `SLINT_SCALE_FACTOR` can override `scale`, which only Slint reads. Windows
/// still draws the frame at the monitor's real `dpi`.
pub(super) fn outer_size(
    (width, height): (f32, f32),
    scale: f64,
    dpi: u32,
    resizable: bool,
) -> (i32, i32) {
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: (f64::from(width) * scale).round() as i32,
        bottom: (f64::from(height) * scale).round() as i32,
    };
    // SAFETY: `rect` is a valid in/out pointer for the duration of the call. On
    // failure it is left as it was, the content alone, which is still near centre.
    let _ = unsafe {
        AdjustWindowRectExForDpi(&mut rect, style(resizable), false, WS_EX_WINDOWEDGE, dpi)
    };
    (rect.right - rect.left, rect.bottom - rect.top)
}

/// The styles winit 0.30 gives a decorated window (`WindowFlags::to_window_styles`).
/// Only `WS_SIZEBOX` can change the frame. Windows 10 and 11 pad a fixed frame
/// to the same size, but older themes draw a resize frame thicker.
fn style(resizable: bool) -> WINDOW_STYLE {
    let style = WS_CAPTION | WS_BORDER | WS_CLIPSIBLINGS | WS_SYSMENU | WS_MINIMIZEBOX;
    if resizable {
        style | WS_SIZEBOX | WS_MAXIMIZEBOX
    } else {
        style
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Frame added on each side and on top, as `(left + right, top + bottom)`.
    fn frame(outer: (i32, i32), content: (i32, i32)) -> (i32, i32) {
        (outer.0 - content.0, outer.1 - content.1)
    }

    #[test]
    fn the_outer_size_is_the_scaled_content_plus_a_frame() {
        let outer = outer_size((780.0, 520.0), 1.0, 96, false);
        let (side, top) = frame(outer, (780, 520));
        assert!(side > 0, "no side frame: {outer:?}");
        assert!(top > side, "the title bar is taller than a side: {outer:?}");
    }

    #[test]
    fn the_content_scales_with_the_monitor() {
        let at_100 = outer_size((760.0, 560.0), 1.0, 96, true);
        let at_150 = outer_size((760.0, 560.0), 1.5, 144, true);
        assert!(at_150.0 >= 1140 && at_150.1 >= 840, "{at_150:?}");
        let (side_100, top_100) = frame(at_100, (760, 560));
        let (side_150, top_150) = frame(at_150, (1140, 840));
        assert!(
            side_150 > side_100 && top_150 > top_100,
            "the frame grows too"
        );
    }

    /// Windows 10 and 11 pad both frames to the same size; older themes drew the
    /// resize frame thicker. Never thinner.
    #[test]
    fn a_resizable_frame_is_never_thinner() {
        let fixed = outer_size((760.0, 560.0), 1.0, 96, false);
        let resizable = outer_size((760.0, 560.0), 1.0, 96, true);
        assert!(
            resizable.0 >= fixed.0 && resizable.1 >= fixed.1,
            "{fixed:?} {resizable:?}"
        );
    }

    /// `SLINT_SCALE_FACTOR` scales the content only: the frame stays at the
    /// monitor's DPI.
    #[test]
    fn a_scale_override_leaves_the_frame_at_the_monitor_dpi() {
        let plain = outer_size((760.0, 560.0), 1.0, 96, true);
        let overridden = outer_size((760.0, 560.0), 1.5, 96, true);
        assert_eq!(frame(plain, (760, 560)), frame(overridden, (1140, 840)));
    }
}
