//! Line breaks inside a gõ tắt expansion.
//!
//! A line break cannot go out as a character like the rest of the text: some apps drop
//! U+000A arriving that way, and the key that makes one is not the same everywhere. A
//! plain Enter would send a chat message halfway through. Shift+Enter starts a new line
//! in chat boxes, documents and plain text fields alike, so that is what goes out, but
//! for the apps where it means something else.

use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, VIRTUAL_KEY, VK_MENU, VK_RETURN, VK_SHIFT,
};

use super::events::{text, vk_event};
use super::trigger::VK_RETURN_SCAN;

const LINE_FEED: u16 = b'\n' as u16;

/// Scan codes of the left Shift and Alt; see [`super::events::VK_BACK_SCAN`].
const VK_SHIFT_SCAN: u16 = 0x2A;
const VK_MENU_SCAN: u16 = 0x38;

/// Apps where Alt+Enter breaks a line, by lowercased exe file name. In Excel,
/// Shift+Enter leaves the cell for the one above.
const ALT_APPS: &[&str] = &["excel.exe"];

/// Whether the focused app is one of them, written by the foreground hook.
static FOREGROUND_TAKES_ALT: AtomicBool = AtomicBool::new(false);

/// Record the app that just took focus.
pub(super) fn note_foreground(app_id: &str) {
    FOREGROUND_TAKES_ALT.store(ALT_APPS.contains(&app_id), Ordering::Relaxed);
}

/// `units` as typed into the focused app.
pub(super) fn typed(units: &[u16]) -> Vec<INPUT> {
    if !units.contains(&LINE_FEED) {
        return text(units);
    }
    let held = |key: VIRTUAL_KEY| unsafe { GetAsyncKeyState(key.0.into()) } < 0;
    let (key, scan) = if FOREGROUND_TAKES_ALT.load(Ordering::Relaxed) {
        (VK_MENU, VK_MENU_SCAN)
    } else {
        (VK_SHIFT, VK_SHIFT_SCAN)
    };
    // One the user is holding, for the `?` that ended the trigger, does the job, and
    // must not come up under their finger.
    typed_with((!held(key)).then_some((key, scan)), units)
}

/// `units`, with Enter for each line feed, pressed while `modifier` is down.
fn typed_with(modifier: Option<(VIRTUAL_KEY, u16)>, units: &[u16]) -> Vec<INPUT> {
    let hold = |up: bool| modifier.map(|(key, scan)| vk_event(key, scan, up));
    let mut inputs = Vec::with_capacity(units.len() * 2);
    for (at, line) in units.split(|&unit| unit == LINE_FEED).enumerate() {
        if at > 0 {
            inputs.extend(hold(false));
            inputs.push(vk_event(VK_RETURN, VK_RETURN_SCAN, false));
            inputs.push(vk_event(VK_RETURN, VK_RETURN_SCAN, true));
            inputs.extend(hold(true));
        }
        inputs.extend(text(line));
    }
    inputs
}

/// The first unit from which a lead can be taken: any character does, as it is deleted
/// again, but a line break is a key press, and could be more than that to the app.
pub(super) fn after_breaks(units: &[u16]) -> &[u16] {
    let breaks = units.iter().take_while(|&&unit| unit == LINE_FEED).count();
    &units[breaks..]
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::Input::KeyboardAndMouse::KEYEVENTF_KEYUP;

    /// `(wVk, wScan, keyup)` of every event for `output`.
    fn events(modifier: Option<(VIRTUAL_KEY, u16)>, output: &str) -> Vec<(u16, u16, bool)> {
        let units: Vec<u16> = output.encode_utf16().collect();
        typed_with(modifier, &units)
            .iter()
            .map(|input| {
                let key = unsafe { input.Anonymous.ki };
                let up = key.dwFlags.0 & KEYEVENTF_KEYUP.0 != 0;
                (key.wVk.0, key.wScan, up)
            })
            .collect()
    }

    #[test]
    fn a_line_break_is_enter_under_a_modifier() {
        let (shift, enter) = (VK_SHIFT.0, VK_RETURN.0);
        assert_eq!(
            events(Some((VK_SHIFT, VK_SHIFT_SCAN)), "a\nb"),
            [
                (0, 'a' as u16, false),
                (0, 'a' as u16, true),
                (shift, VK_SHIFT_SCAN, false),
                (enter, VK_RETURN_SCAN, false),
                (enter, VK_RETURN_SCAN, true),
                (shift, VK_SHIFT_SCAN, true),
                (0, 'b' as u16, false),
                (0, 'b' as u16, true),
            ]
        );
    }

    #[test]
    fn a_modifier_already_held_is_left_alone() {
        let keys: Vec<_> = events(None, "\n\n").iter().map(|e| e.0).collect();
        assert_eq!(keys, [VK_RETURN.0; 4]);
    }

    #[test]
    fn the_lead_is_never_a_line_break() {
        let units: Vec<u16> = "\n\nab".encode_utf16().collect();
        assert_eq!(after_breaks(&units), &units[2..]);
        assert!(after_breaks(&units[..2]).is_empty());
    }
}
