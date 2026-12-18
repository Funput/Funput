//! The monitor under a point, and the part of it the taskbar leaves free.
//!
//! Shared because both processes place something next to the tray icon — the
//! background process its right-click menu, the UI process the Control Center
//! flyout — and both must stay off the taskbar.
//!
//! The bound is the work area of the monitor the point is on, never the primary
//! screen's: the taskbar can be on any display, and a monitor left of the primary
//! has negative coordinates, where a fixed origin would land on the wrong screen.
//!
//! The UI process also centres its Cài đặt and Chuyển mã windows on the monitor
//! under the cursor before Slint creates them, so it needs that monitor's scale.

use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETWORKAREA, SystemParametersInfoW, USER_DEFAULT_SCREEN_DPI,
};

/// The monitor `point` is on, or the nearest one.
pub fn at(point: POINT) -> HMONITOR {
    unsafe { MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST) }
}

/// Work area — screen minus taskbar — of `monitor`, in physical pixels.
///
/// Falls back to the primary monitor's, which `MONITOR_DEFAULTTONEAREST` already
/// makes all but unreachable: it only matters if `GetMonitorInfoW` itself fails.
pub fn work_area(monitor: HMONITOR) -> RECT {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
        return info.rcWork;
    }
    primary_work_area()
}

fn primary_work_area() -> RECT {
    let mut rect = RECT::default();
    let ptr = std::ptr::from_mut(&mut rect).cast();
    let _ = unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(ptr), Default::default()) };
    rect
}

/// Effective DPI of `monitor`, which is what Windows draws a window frame at
/// there. `96` if Windows cannot say.
pub fn dpi(monitor: HMONITOR) -> u32 {
    let (mut dpi_x, mut dpi_y) = (0, 0);
    match unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) } {
        Ok(()) if dpi_x > 0 => dpi_x,
        _ => USER_DEFAULT_SCREEN_DPI,
    }
}

/// Physical pixels per logical one for a Slint window on `monitor`, or what
/// `SLINT_SCALE_FACTOR` says, since Slint honours it too.
///
/// Only the content follows the override: the frame stays at [`dpi`].
pub fn scale(monitor: HMONITOR) -> f64 {
    scale_override(std::env::var("SLINT_SCALE_FACTOR").ok().as_deref())
        .unwrap_or_else(|| f64::from(dpi(monitor)) / f64::from(USER_DEFAULT_SCREEN_DPI))
}

/// `SLINT_SCALE_FACTOR` parsed the way Slint parses it: a positive number, or none.
fn scale_override(value: Option<&str>) -> Option<f64> {
    value
        .and_then(|v| v.parse::<f32>().ok())
        .filter(|scale| *scale > 0.0)
        .map(f64::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scale_override_is_read_the_way_slint_reads_it() {
        assert_eq!(scale_override(Some("1.5")), Some(1.5));
        assert_eq!(scale_override(Some("2")), Some(2.0));
        assert_eq!(scale_override(Some("0")), None);
        assert_eq!(scale_override(Some("-1")), None);
        assert_eq!(scale_override(Some("big")), None);
        assert_eq!(scale_override(None), None);
    }
}
