//! How big a window will be, frame included, before it exists to be measured.
//!
//! Slint sizes the content from its logical size and the monitor's scale. Windows
//! adds the frame winit asked for, drawn at the monitor's DPI.

use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::UI::HiDpi::AdjustWindowRectExForDpi;
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, WINDOW_STYLE, WS_BORDER, WS_CAPTION, WS_CLIPSIBLINGS, WS_EX_WINDOWEDGE,
    WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_SIZEBOX, WS_SYSMENU,
};

use crate::shared::monitor;

/// How the monitor a window opens on frames its content.
pub(super) struct Frame {
    /// Physical pixels per logical one of the content. `SLINT_SCALE_FACTOR` can
    /// override it, which only Slint reads: Windows still draws at the real `dpi`.
    pub scale: f64,
    pub dpi: u32,
}

impl Frame {
    /// Of the monitor the pointer is on, with its work area.
    pub fn under_cursor() -> (Self, RECT) {
        let target = monitor::at(cursor());
        let frame = Self {
            scale: monitor::scale(target),
            dpi: monitor::dpi(target),
        };
        (frame, monitor::work_area(target))
    }

    /// Outer size in physical pixels, frame included, of a window whose content is
    /// `width` x `height` logical pixels.
    pub fn outer_size(&self, (width, height): (f32, f32)) -> (i32, i32) {
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: (f64::from(width) * self.scale).round() as i32,
            bottom: (f64::from(height) * self.scale).round() as i32,
        };
        // SAFETY: `rect` is a valid in/out pointer for the duration of the call. On
        // failure it is left as it was, the content alone, which is still near centre.
        let _ = unsafe {
            AdjustWindowRectExForDpi(&mut rect, style(), false, WS_EX_WINDOWEDGE, self.dpi)
        };
        (rect.right - rect.left, rect.bottom - rect.top)
    }

    /// `size`, or as much of it as `work` has room for once framed, in logical pixels.
    pub fn fit(&self, (width, height): (f32, f32), work: RECT) -> (f32, f32) {
        let (side, top) = self.outer_size((0.0, 0.0));
        let room = |extent: i32, frame: i32| (f64::from(extent - frame) / self.scale) as f32;
        (
            width.min(room(work.right - work.left, side)),
            height.min(room(work.bottom - work.top, top)),
        )
    }
}

fn cursor() -> POINT {
    let mut point = POINT::default();
    // SAFETY: `point` is a valid out-pointer. On failure it stays at the origin,
    // which resolves to the primary monitor.
    let _ = unsafe { GetCursorPos(&mut point) };
    point
}

/// The styles winit 0.30 gives a decorated window that can be resized, which every
/// centred one can (`WindowFlags::to_window_styles`).
fn style() -> WINDOW_STYLE {
    WS_CAPTION
        | WS_BORDER
        | WS_CLIPSIBLINGS
        | WS_SYSMENU
        | WS_MINIMIZEBOX
        | WS_SIZEBOX
        | WS_MAXIMIZEBOX
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(scale: f64, dpi: u32) -> Frame {
        Frame { scale, dpi }
    }

    /// Frame added on each side and on top, as `(left + right, top + bottom)`.
    fn frame(outer: (i32, i32), content: (i32, i32)) -> (i32, i32) {
        (outer.0 - content.0, outer.1 - content.1)
    }

    #[test]
    fn the_outer_size_is_the_scaled_content_plus_a_frame() {
        let outer = at(1.0, 96).outer_size((1000.0, 680.0));
        let (side, top) = frame(outer, (1000, 680));
        assert!(side > 0, "no side frame: {outer:?}");
        assert!(top > side, "the title bar is taller than a side: {outer:?}");
    }

    #[test]
    fn the_content_scales_with_the_monitor() {
        let at_100 = at(1.0, 96).outer_size((760.0, 560.0));
        let at_150 = at(1.5, 144).outer_size((760.0, 560.0));
        assert!(at_150.0 >= 1140 && at_150.1 >= 840, "{at_150:?}");
        let (side_100, top_100) = frame(at_100, (760, 560));
        let (side_150, top_150) = frame(at_150, (1140, 840));
        assert!(
            side_150 > side_100 && top_150 > top_100,
            "the frame grows too"
        );
    }

    /// `SLINT_SCALE_FACTOR` scales the content only: the frame stays at the
    /// monitor's DPI.
    #[test]
    fn a_scale_override_leaves_the_frame_at_the_monitor_dpi() {
        let plain = at(1.0, 96).outer_size((760.0, 560.0));
        let overridden = at(1.5, 96).outer_size((760.0, 560.0));
        assert_eq!(frame(plain, (760, 560)), frame(overridden, (1140, 840)));
    }

    fn work(width: i32, height: i32) -> RECT {
        RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        }
    }

    #[test]
    fn a_window_that_fits_opens_as_large_as_it_asks() {
        let fitted = at(1.0, 96).fit((1000.0, 680.0), work(1920, 1032));
        assert_eq!(fitted, (1000.0, 680.0));
    }

    /// A 1080p laptop at 200 %: the whole window, frame included, stays on screen.
    #[test]
    fn a_window_too_large_for_the_screen_fills_it() {
        let frame = at(2.0, 192);
        let fitted = frame.fit((1000.0, 680.0), work(1920, 984));
        let (width, height) = frame.outer_size(fitted);
        assert!(fitted.0 < 1000.0 && fitted.1 < 680.0, "{fitted:?}");
        assert!((width - 1920).abs() <= 1 && (height - 984).abs() <= 1);
    }
}
