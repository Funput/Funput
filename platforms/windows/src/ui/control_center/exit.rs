//! What the flyout's exit code tells the process that opened it: that it was only
//! dismissed, or which Settings page the user asked for.

use std::sync::atomic::{AtomicU8, Ordering};

use crate::Page;

pub(in crate::ui) const DISMISS: u8 = 0;

/// The pages the flyout can open, by the code it exits with. A quick setting with a
/// page of its own needs it here.
///
/// Codes keep their meaning, so that a parent and a child of different versions never
/// mistake one page for another. 12 was the keyboard page.
const PAGES: &[(u8, Page)] = &[(10, Page::Overview), (11, Page::Shortcuts)];

static CODE: AtomicU8 = AtomicU8::new(DISMISS);

/// The Settings page an exit code asks for.
pub(in crate::ui) fn page(code: u8) -> Option<Page> {
    PAGES.iter().find(|(c, _)| *c == code).map(|(_, p)| *p)
}

/// The code to exit with once the event loop has ended.
pub(super) fn code() -> u8 {
    CODE.load(Ordering::SeqCst)
}

pub(super) fn dismiss() {
    quit(DISMISS);
}

/// Close the flyout and have its parent open Settings on `page`, one of [`PAGES`].
pub(super) fn open_page(page: Page) {
    if let Some(code) = code_for(page) {
        quit(code);
    }
}

pub(super) fn code_for(page: Page) -> Option<u8> {
    PAGES.iter().find(|(_, p)| *p == page).map(|(c, _)| *c)
}

fn quit(code: u8) {
    CODE.store(code, Ordering::SeqCst);
    let _ = slint::quit_event_loop();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_pages_share_a_code() {
        for (code, asked) in PAGES {
            assert_ne!(*code, DISMISS);
            assert_eq!(page(*code), Some(*asked));
        }
    }
}
