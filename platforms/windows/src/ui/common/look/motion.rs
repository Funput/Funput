//! Whether Windows wants its windows to move.

use windows::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW};
use windows::core::BOOL;

/// Settings > Accessibility > Visual effects > Animation effects. On if Windows
/// cannot say, which is also its default.
pub(crate) fn wanted() -> bool {
    let mut on = BOOL::from(true);
    let ptr = std::ptr::from_mut(&mut on).cast();
    // SAFETY: this query writes one BOOL, which `ptr` points at.
    let asked = unsafe {
        SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(ptr), Default::default())
    };
    asked.is_err() || on.as_bool()
}
