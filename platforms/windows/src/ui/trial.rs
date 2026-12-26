//! Typing tried out in a window of ours, which the hook does not reach: Slint hands over
//! each key, and [`Trial`] types it with the engine the keyboard uses.

use funput_desktop::Trial;
use slint::platform::Key;

/// Type what Slint calls `text`. False when it is a key that types nothing.
pub(super) fn press(trial: &mut Trial, text: &str) -> bool {
    match text.chars().next() {
        Some(c) if c == char::from(Key::Backspace) => trial.backspace(),
        Some(c) if c == char::from(Key::Return) => trial.enter(),
        Some(c) if is_typed(c) => trial.key(c),
        _ => return false,
    }
    true
}

/// Arrows, F-keys and the like: Slint gives them private-use characters.
pub(super) fn is_typed(c: char) -> bool {
    !c.is_control() && !('\u{e000}'..='\u{f8ff}').contains(&c)
}
