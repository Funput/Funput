//! Where the flyout sits: anchored to the tray icon, always fully on screen.
//!
//! Anchoring alone is not enough. A tray icon is near a corner by definition, so a
//! flyout centred on it runs off the edge — the icon sitting 120px from the right of
//! a 2560px screen put a 340px-wide flyout 62px past it, and Windows does not pull
//! it back. Every system flyout slides along the taskbar instead of hanging off, so
//! this does too.
//!
//! The bound is the *work area of the monitor the icon is on*, not the primary
//! screen: the taskbar can be on any display, and a monitor left of the primary has
//! negative coordinates, where clamping to a fixed origin would fling the flyout
//! onto the wrong screen.

use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::Graphics::Gdi::HMONITOR;

use crate::shared::monitor;

/// Breathing room kept between the flyout and both the icon and the screen edge.
const GAP: f64 = 8.0;

/// A rectangle in physical screen pixels — the units the tray reports and Slint
/// positions in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Rect {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

impl Rect {
    pub(super) fn from_size(left: f64, top: f64, width: f64, height: f64) -> Self {
        Self {
            left,
            top,
            right: left + width,
            bottom: top + height,
        }
    }
}

impl From<RECT> for Rect {
    fn from(rect: RECT) -> Self {
        Self {
            left: f64::from(rect.left),
            top: f64::from(rect.top),
            right: f64::from(rect.right),
            bottom: f64::from(rect.bottom),
        }
    }
}

/// Top-left corner, in physical pixels, for a flyout measuring `width` x `height`
/// *logical* pixels, next to `tray` and inside its monitor's work area.
///
/// Logical, because the flyout is placed before its window exists — Slint creates
/// it once the event loop runs — so the only size it has is measured at a scale of
/// `1.0`. Taken as physical, that put the flyout 25 % too low and too far right at
/// 125 %: over the taskbar below it, or beside it with the taskbar on the right.
pub(super) fn place(tray: Rect, width: f64, height: f64) -> (i32, i32) {
    let scale = monitor::scale(monitor_of(tray));
    anchor(tray, work_area(tray), width * scale, height * scale)
}

/// The tallest flyout, in logical pixels, that [`place`] can put next to `tray`.
pub(super) fn room(tray: Rect) -> f64 {
    tallest(tray, work_area(tray)) / monitor::scale(monitor_of(tray))
}

/// The tallest flyout [`anchor`] can keep both inside `work` and off the icon.
///
/// An icon on the taskbar leaves the whole work area. One inside it, because the
/// taskbar hides itself or the icon is in the overflow popup, leaves only what is
/// above it, or below when that is more.
fn tallest(tray: Rect, work: Rect) -> f64 {
    let beside = tray.right <= work.left || tray.left >= work.right;
    let height = if beside {
        work.bottom - work.top
    } else {
        let above = tray.top.min(work.bottom) - work.top;
        let below = work.bottom - tray.bottom.max(work.top);
        above.max(below)
    };
    height - 2.0 * GAP
}

/// Top-left corner for a `width` x `height` flyout anchored to `tray`, kept inside
/// `work`.
///
/// Above the icon when there is room, below it when there is not — a taskbar at the
/// top of the screen leaves nothing above. Horizontally it starts centred on the
/// icon and then slides just far enough to fit.
fn anchor(tray: Rect, work: Rect, width: f64, height: f64) -> (i32, i32) {
    let mut y = tray.top - height - GAP;
    if y < work.top + GAP {
        y = tray.bottom + GAP;
    }
    let x = (tray.left + tray.right) / 2.0 - width / 2.0;
    (
        fit(x, work.left, work.right, width).round() as i32,
        fit(y, work.top, work.bottom, height).round() as i32,
    )
}

/// Slide `start..start + extent` inside `low..high`, keeping [`GAP`] at whichever
/// edge it ends up against.
///
/// The low edge is applied last, so it wins for a flyout taller or wider than the
/// work area: what stays visible is then the top-left of it, which is where the
/// title and the toggle are.
fn fit(start: f64, low: f64, high: f64, extent: f64) -> f64 {
    start.min(high - extent - GAP).max(low + GAP)
}

/// The monitor under the middle of `tray`, or the nearest one.
fn monitor_of(tray: Rect) -> HMONITOR {
    monitor::at(POINT {
        x: ((tray.left + tray.right) / 2.0) as i32,
        y: ((tray.top + tray.bottom) / 2.0) as i32,
    })
}

/// Work area — screen minus taskbar — of the monitor under the middle of `tray`.
fn work_area(tray: Rect) -> Rect {
    monitor::work_area(monitor_of(tray)).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 2560x1440 screen with a 40px taskbar along the bottom.
    fn work() -> Rect {
        Rect::from_size(0.0, 0.0, 2560.0, 1400.0)
    }

    /// The tray icon, 24x24, `from_right` pixels in from the right screen edge.
    fn tray(from_right: f64) -> Rect {
        Rect::from_size(2560.0 - from_right, 1400.0, 24.0, 24.0)
    }

    #[test]
    fn it_sits_centred_above_the_icon_when_that_fits() {
        let (x, y) = anchor(tray(380.0), work(), 340.0, 351.0);
        assert_eq!((x, y), (2022, 1041));
    }

    #[test]
    fn it_slides_in_instead_of_running_off_the_right_edge() {
        // The reported bug: centred on an icon this close, the flyout reached 2622
        // on a 2560 screen and the last 62px were simply not drawn.
        let (x, _) = anchor(tray(120.0), work(), 340.0, 351.0);
        assert_eq!(x + 340, 2560 - GAP as i32);
        assert!(x < 2560 - 340);
    }

    #[test]
    fn it_slides_in_from_the_left_edge_too() {
        let left_tray = Rect::from_size(4.0, 1400.0, 24.0, 24.0);
        let (x, _) = anchor(left_tray, work(), 340.0, 351.0);
        assert_eq!(x, GAP as i32);
    }

    #[test]
    fn it_drops_below_the_icon_when_the_taskbar_is_at_the_top() {
        // Work area starts at y=40, icon at the very top: nothing fits above it.
        let top_work = Rect::from_size(0.0, 40.0, 2560.0, 1400.0);
        let top_tray = Rect::from_size(2440.0, 40.0, 24.0, 24.0);
        let (_, y) = anchor(top_tray, top_work, 340.0, 351.0);
        assert_eq!(y, (40.0 + 24.0 + GAP) as i32);
    }

    #[test]
    fn it_stays_on_a_monitor_that_sits_left_of_the_primary() {
        // Negative coordinates: clamping to a fixed origin would have thrown the
        // flyout onto the primary screen instead.
        let left_work = Rect::from_size(-1920.0, 0.0, 1920.0, 1040.0);
        let left_tray = Rect::from_size(-100.0, 1040.0, 24.0, 24.0);
        let (x, y) = anchor(left_tray, left_work, 340.0, 351.0);
        assert!(x >= -1920 + GAP as i32, "x={x} escaped the left monitor");
        assert!(x + 340 <= 0 - GAP as i32, "x={x} spilled onto the primary");
        assert_eq!(y, (1040.0 - 351.0 - GAP) as i32);
    }

    /// The reported bug, measured on a 2560x1440 screen at 125 %: anchored at its
    /// unscaled 340x351, the flyout that appeared was 425x439 and ran 80px into the
    /// taskbar and 77px off the right edge. Anchored at the scaled size, it fits.
    #[test]
    fn a_flyout_anchored_at_its_scaled_size_clears_the_taskbar() {
        let (scale, width, height) = (1.25, 340.0, 351.0);
        let (unscaled_x, unscaled_y) = anchor(tray(120.0), work(), width, height);
        assert!(
            unscaled_y as f64 + height * scale > 1400.0,
            "the bug, restated"
        );
        assert!(unscaled_x as f64 + width * scale > 2560.0, "…on both edges");

        let (x, y) = anchor(tray(120.0), work(), width * scale, height * scale);
        // Within the pixel `anchor` rounds to: 351 x 1.25 is 438.75.
        assert!((y as f64 + height * scale - (1400.0 - GAP)).abs() < 1.0);
        assert!((x as f64 + width * scale - (2560.0 - GAP)).abs() < 1.0);
    }

    /// The same report with the taskbar moved to the right: a 64px-wide bar, the
    /// tray near its bottom. The flyout must stay left of it at any size.
    #[test]
    fn a_taskbar_on_the_right_is_not_covered_either() {
        let work = Rect::from_size(0.0, 0.0, 2560.0 - 80.0, 1440.0);
        let tray = Rect::from_size(2500.0, 1300.0, 40.0, 40.0);
        let (width, height) = (340.0 * 1.25, 351.0 * 1.25);
        let (x, y) = anchor(tray, work, width, height);
        assert_eq!(x as f64 + width, 2480.0 - GAP);
        assert!(y as f64 + height <= tray.top - GAP + 1.0, "above the icon");
    }

    #[test]
    fn an_icon_on_the_taskbar_leaves_the_whole_work_area() {
        assert_eq!(tallest(tray(120.0), work()), 1400.0 - 2.0 * GAP);
        let right = Rect::from_size(2500.0, 1300.0, 40.0, 40.0);
        let beside = Rect::from_size(0.0, 0.0, 2480.0, 1440.0);
        assert_eq!(tallest(right, beside), 1440.0 - 2.0 * GAP);
    }

    /// In the overflow popup, or on a taskbar that hides itself.
    #[test]
    fn the_tallest_flyout_clears_an_icon_inside_the_work_area() {
        let icon = Rect::from_size(2300.0, 1250.0, 40.0, 40.0);
        let height = tallest(icon, work());
        let (_, y) = anchor(icon, work(), 340.0, height);
        assert_eq!(f64::from(y) + height, icon.top - GAP);
    }

    #[test]
    fn a_flyout_larger_than_the_work_area_keeps_its_top_left_visible() {
        let (x, y) = anchor(tray(120.0), work(), 4000.0, 2000.0);
        assert_eq!((x, y), (GAP as i32, GAP as i32));
    }
}
