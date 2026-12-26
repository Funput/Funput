//! Text in and out: pasting it, copying the result, and noticing what was copied before
//! the window opened.

use std::time::Duration;

use super::{view, win32, worker};
use crate::ConvertMode;

/// A paste longer than this is not for a text field: laying it out is what takes time.
const LONG_PASTE: usize = 20_000;

/// The key of the empty window.
pub(super) fn paste() {
    match win32::read() {
        Some(text) if !text.trim().is_empty() => {
            worker::replace(move |session| session.set_input(text));
        }
        _ => view::with(|_, convert| convert.set_note("Chưa chép đoạn chữ nào".into())),
    }
}

/// Ctrl+V in the text, over what is between `from` and `to`. Another document is not a
/// correction of this one, and one too long for the field never goes near it. False when
/// the field is to do it.
pub(super) fn paste_over(from: i32, to: i32) -> bool {
    let Some(pasted) = win32::read() else {
        return true;
    };
    let mut text = String::new();
    view::with(|_, convert| text = convert.get_text().into());
    let selected = super::at(from)..super::at(to);
    if selected == (0..text.len()) {
        worker::replace(move |session| session.set_input(pasted));
        return true;
    }
    if pasted.chars().nth(LONG_PASTE).is_none() || text.get(selected.clone()).is_none() {
        return false;
    }
    text.replace_range(selected, &pasted);
    worker::replace(move |session| session.amend_input(text));
    true
}

pub(super) fn copy() {
    worker::ask(|session| {
        let Some(text) = session.result_text() else {
            return;
        };
        let written = win32::write(&text);
        view::with_later(move |_, convert| {
            if !written {
                return convert.set_note("Chưa chép được, bạn bấm lại nhé".into());
            }
            convert.set_copied(true);
            slint::Timer::single_shot(Duration::from_secs(2), || {
                view::with(|_, convert| convert.set_copied(false));
            });
        });
    });
}

/// If a text in an old charset was copied, offer that one. It is looked at, never kept.
pub(super) fn look() {
    let mut waiting = false;
    view::with(|_, convert| waiting = convert.get_mode() == ConvertMode::Empty);
    if !waiting {
        return;
    }
    // Another program may have to be waited for, and what it copied may be long.
    std::thread::spawn(|| {
        let seen = win32::read().and_then(|text| funput_convert::glance(&text));
        view::with_later(move |_, convert| {
            if convert.get_mode() != ConvertMode::Empty {
                return;
            }
            convert.set_offered(seen.is_some());
            let (before, after) = match &seen {
                Some(seen) => (seen.before.as_str(), seen.after.as_str()),
                None => super::OWN_WORDS,
            };
            convert.set_before(before.into());
            convert.set_after(after.into());
        });
    });
}
