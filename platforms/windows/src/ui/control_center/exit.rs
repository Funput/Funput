//! What the flyout's exit code tells the process that opened it: that it was only
//! dismissed, or which Settings tab the user asked for.

use std::sync::atomic::{AtomicU8, Ordering};

pub(in crate::ui) const DISMISS: u8 = 0;

/// The tabs the flyout can open, by the code it exits with. A quick setting with a
/// page of its own needs its tab here.
///
/// Codes keep their meaning, so that a parent and a child of different versions never
/// mistake one tab for another. 12 was the keyboard tab.
const TABS: &[(u8, &str)] = &[(10, "overview"), (11, "shortcuts")];

static CODE: AtomicU8 = AtomicU8::new(DISMISS);

/// The Settings tab an exit code asks for.
pub(in crate::ui) fn tab(code: u8) -> Option<&'static str> {
    TABS.iter().find(|(c, _)| *c == code).map(|(_, tab)| *tab)
}

/// The code to exit with once the event loop has ended.
pub(super) fn code() -> u8 {
    CODE.load(Ordering::SeqCst)
}

pub(super) fn dismiss() {
    quit(DISMISS);
}

/// Close the flyout and have its parent open Settings on `tab`, one of [`TABS`].
pub(super) fn open_tab(tab: &str) {
    if let Some(code) = code_for(tab) {
        quit(code);
    }
}

pub(super) fn code_for(tab: &str) -> Option<u8> {
    TABS.iter().find(|(_, t)| *t == tab).map(|(code, _)| *code)
}

fn quit(code: u8) {
    CODE.store(code, Ordering::SeqCst);
    let _ = slint::quit_event_loop();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tab_is_one_settings_has() {
        let sidebar = include_str!("../../../ui/shell/sidebar.slint");
        for (_, tab) in TABS {
            assert!(sidebar.contains(&format!("id: \"{tab}\"")), "{tab}");
        }
    }

    #[test]
    fn no_two_tabs_share_a_code() {
        for (code, name) in TABS {
            assert_ne!(*code, DISMISS);
            assert_eq!(tab(*code), Some(*name));
        }
    }
}
