//! Turn a key event recorded in the Settings window into a [`KeyCombo`].
//!
//! The page captures plain Slint key events (no global hook) into a [`KeyPress`]: the
//! key arrives as text, a printable char or one of the function-key
//! code points in [`slint::platform::Key`]. A printable char is mapped through
//! `VkKeyScanExW` on the user's *current* keyboard layout, so the stored VK is
//! exactly what the low-level hook will see for that physical key. This is
//! what makes custom combos work on layouts where the fixed presets don't
//! (e.g. `Ctrl+\`` / `VK_OEM_3` only exists on US-like layouts).
//!
//! A combo can also be modifiers alone (Ctrl+Shift, Alt+Shift) — the shape most
//! Vietnamese IMEs use for the VI/EN toggle. Those carry no VK and the hook
//! matches them on release; see [`crate::background::hotkey`].

use crate::KeyPress;
use funput_config::{KeyCombo, NO_KEY};

mod keys;

use keys::map_key;
pub use keys::tell_unheard;

/// Validate + map one recording. Without a key it is a bare modifier gesture the user
/// let go of. `None` = not recordable, and the recorder shows its hint instead.
pub fn record(press: &KeyPress) -> Option<KeyCombo> {
    let (vk, label) = match press.key.chars().next() {
        None => modifiers_alone(press)?,
        Some(key) => main_key(key, press)?,
    };
    Some(KeyCombo {
        vk,
        ctrl: press.ctrl,
        alt: press.alt,
        shift: press.shift,
        win: press.win,
        label,
    })
}

/// A hotkey of nothing but modifiers (Ctrl+Shift, Alt+Shift…). At least two are
/// required: a lone modifier is pressed constantly during ordinary typing.
fn modifiers_alone(press: &KeyPress) -> Option<(u16, String)> {
    let held = [press.ctrl, press.alt, press.shift, press.win];
    (held.into_iter().filter(|held| *held).count() >= 2).then(|| (NO_KEY, String::new()))
}

/// A main key plus modifiers. Needs Ctrl/Alt/Win, as Shift alone is normal typing
/// (same rule as the macOS recorder), and a key with a VK on this layout.
fn main_key(key: char, press: &KeyPress) -> Option<(u16, String)> {
    (press.ctrl || press.alt || press.win).then(|| map_key(key))?
}

/// Combos Windows itself acts on. Recording them still works, but the OS will
/// fight the hotkey (layout switcher, window menu, task switcher), so the UI
/// says so beside the keys, for as long as they are in use.
pub fn system_conflict(c: &KeyCombo) -> bool {
    // Win+<anything> is OS-reserved almost without exception (Win+Space is the
    // layout switcher — the exact conflict this feature exists to avoid).
    if c.win {
        return true;
    }
    let alt_only = c.alt && !c.ctrl;
    (c.vk == 0x09 && alt_only) // Alt+Tab / Alt+Shift+Tab task switcher
        || (c.vk == 0x20 && alt_only && !c.shift) // Alt+Space window menu
        || (c.vk == 0x1B && c.ctrl) // Ctrl+Esc opens Start
        || (c.vk == 0x2E && c.ctrl && c.alt) // Ctrl+Alt+Del (unhookable anyway)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// `key`, empty for none, with the modifiers named in `held`.
    pub fn press(held: &str, key: &str) -> KeyPress {
        let holds = |name| held.split(' ').any(|modifier| modifier == name);
        KeyPress {
            key: key.into(),
            ctrl: holds("ctrl"),
            alt: holds("alt"),
            shift: holds("shift"),
            win: holds("win"),
        }
    }

    #[test]
    fn rejects_shift_only_but_accepts_a_real_modifier() {
        assert!(record(&press("shift", "V")).is_none());
        let recorded = record(&press("ctrl shift", " ")).unwrap();
        assert_eq!(recorded.vk, 0x20);
        assert!(recorded.ctrl);
        assert!(recorded.shift);
        assert_eq!(recorded.label, "Space");
    }

    #[test]
    fn records_a_bare_modifier_pair_but_not_a_lone_modifier() {
        let ctrl_shift = record(&press("ctrl shift", "")).unwrap();
        assert!(ctrl_shift.is_modifier_only());
        assert_eq!(ctrl_shift.caps(), ["Ctrl", "Shift"]);
        // One modifier is held constantly while typing — never a hotkey.
        assert!(record(&press("ctrl", "")).is_none());
        assert!(record(&press("shift", "")).is_none());
    }

    #[test]
    fn flags_system_shortcuts_without_blocking_them() {
        let win_space = record(&press("win", " ")).unwrap();
        assert!(system_conflict(&win_space));

        let ctrl_space = record(&press("ctrl", " ")).unwrap();
        assert!(!system_conflict(&ctrl_space));
    }
}
