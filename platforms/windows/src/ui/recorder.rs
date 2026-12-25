//! Turn a key event recorded in the Settings window into a [`KeyCombo`].
//!
//! The page captures plain Slint key events (no global hook): the
//! pressed key arrives as text — a printable char or one of the function-key
//! code points in [`slint::platform::Key`]. A printable char is mapped through
//! `VkKeyScanExW` on the user's *current* keyboard layout, so the stored VK is
//! exactly what the low-level hook will see for that physical key. This is
//! what makes custom combos work on layouts where the fixed presets don't
//! (e.g. `Ctrl+\`` / `VK_OEM_3` only exists on US-like layouts).
//!
//! A combo can also be modifiers alone (Ctrl+Shift, Alt+Shift) — the shape most
//! Vietnamese IMEs use for the VI/EN toggle. Those carry no VK and the hook
//! matches them on release; see [`crate::background::hotkey`].

use funput_config::{KeyCombo, NO_KEY};

mod keys;

use keys::map_key;

/// Validate + map one recording. An empty `text` means the user released a bare
/// modifier gesture; otherwise it is the main key they pressed. `None` = not
/// recordable, and the recorder shows its hint instead.
pub fn record(text: &str, ctrl: bool, alt: bool, shift: bool, win: bool) -> Option<KeyCombo> {
    if text.is_empty() {
        modifier_only(ctrl, alt, shift, win)
    } else {
        with_main_key(text, ctrl, alt, shift, win)
    }
}

/// A hotkey of nothing but modifiers (Ctrl+Shift, Alt+Shift…). At least two are
/// required: a lone modifier is pressed constantly during ordinary typing.
fn modifier_only(ctrl: bool, alt: bool, shift: bool, win: bool) -> Option<KeyCombo> {
    if [ctrl, alt, shift, win].iter().filter(|held| **held).count() < 2 {
        return None;
    }
    Some(KeyCombo {
        vk: NO_KEY,
        ctrl,
        alt,
        shift,
        win,
        label: String::new(),
    })
}

/// A main key plus modifiers. Needs Ctrl/Alt/Win — Shift alone is normal typing
/// (same rule as the macOS recorder) — and a key with a VK on this layout.
fn with_main_key(text: &str, ctrl: bool, alt: bool, shift: bool, win: bool) -> Option<KeyCombo> {
    if !(ctrl || alt || win) {
        return None;
    }
    let (vk, label) = map_key(text.chars().next()?)?;
    Some(KeyCombo {
        vk,
        ctrl,
        alt,
        shift,
        win,
        label,
    })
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
mod tests {
    use super::*;

    #[test]
    fn rejects_shift_only_but_accepts_a_real_modifier() {
        assert!(record("V", false, false, true, false).is_none());
        let recorded = record(" ", true, false, true, false).unwrap();
        assert_eq!(recorded.vk, 0x20);
        assert!(recorded.ctrl);
        assert!(recorded.shift);
        assert_eq!(recorded.label, "Space");
    }

    #[test]
    fn records_a_bare_modifier_pair_but_not_a_lone_modifier() {
        let ctrl_shift = record("", true, false, true, false).unwrap();
        assert!(ctrl_shift.is_modifier_only());
        assert_eq!(ctrl_shift.caps(), ["Ctrl", "Shift"]);
        // One modifier is held constantly while typing — never a hotkey.
        assert!(record("", true, false, false, false).is_none());
        assert!(record("", false, false, true, false).is_none());
    }

    #[test]
    fn flags_system_shortcuts_without_blocking_them() {
        let win_space = record(" ", false, false, false, true).unwrap();
        assert!(system_conflict(&win_space));

        let ctrl_space = record(" ", true, false, false, false).unwrap();
        assert!(!system_conflict(&ctrl_space));
    }
}
