//! Text in and out: pasting it, and copying the result.

use std::time::Duration;

use super::{view, win32, worker};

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
