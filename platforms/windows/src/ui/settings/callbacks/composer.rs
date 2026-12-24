//! Typing Vietnamese in this window's own fields, where the hook does not reach.

use std::cell::RefCell;

use funput_desktop::{Change, FieldComposer, FieldUndo, FieldView};
use slint::ComponentHandle;

use crate::shared::shell;
use crate::{Compose, FieldEdit, SettingsWindow};

/// The field being typed in: one has the focus at a time.
struct Field {
    composer: FieldComposer,
    undo: FieldUndo,
}

thread_local! {
    static FIELD: RefCell<Field> = RefCell::new(Field {
        composer: FieldComposer::new(),
        undo: FieldUndo::default(),
    });
}

fn with<R>(f: impl FnOnce(&mut Field) -> R) -> R {
    FIELD.with(|field| f(&mut field.borrow_mut()))
}

/// The field now holds another text, or it is another field.
pub(in crate::ui::settings) fn start_over() {
    with(|field| {
        shell::read(|settings| field.composer.reset(settings));
        field.undo.clear();
    });
}

pub(super) fn wire(window: &SettingsWindow) {
    let compose = window.global::<Compose>();
    compose.on_focused(start_over);
    compose.on_moved(|| {
        with(|field| {
            shell::read(|settings| field.composer.reset(settings));
            field.undo.pause();
        });
    });
    compose.on_key(|text, cursor, anchor, typed| {
        let character = typed.chars().next().unwrap_or('\0');
        with(|field| {
            let edit = field.composer.key(view(&text, cursor, anchor), character);
            if edit.is_some() {
                let change = match character.is_whitespace() {
                    true => Change::Space,
                    false => Change::Letter,
                };
                field.undo.record(change, &text, offset(cursor));
            }
            to_slint(edit)
        })
    });
    compose.on_backspace(|text, cursor, anchor| {
        with(|field| {
            field.undo.record(Change::Erase, &text, offset(cursor));
            to_slint(Some(field.composer.backspace(view(&text, cursor, anchor))))
        })
    });
    compose.on_changing(|text, cursor| {
        with(|field| {
            shell::read(|settings| field.composer.reset(settings));
            field.undo.record(Change::Other, &text, offset(cursor));
        });
    });
    compose.on_pasted(|text, cursor| match unix_lines(&text, offset(cursor)) {
        Some((text, cursor)) => shown(&text, cursor),
        None => FieldEdit::default(),
    });
    compose.on_undo(|text, cursor| with(|field| moment(field.undo.undo(&text, offset(cursor)))));
    compose.on_redo(|text, cursor| with(|field| moment(field.undo.redo(&text, offset(cursor)))));
}

/// `text` with every line break as a `\n`, and the caret moved along. `None` when it
/// has no other kind.
fn unix_lines(text: &str, cursor: usize) -> Option<(String, usize)> {
    let clean = |text: &str| text.replace("\r\n", "\n").replace('\r', "\n");
    let before = text.get(..cursor)?;
    text.contains('\r')
        .then(|| (clean(text), clean(before).len()))
}

/// Slint hands over byte offsets as `int`; a negative one means the start.
fn offset(value: i32) -> usize {
    usize::try_from(value).unwrap_or(0)
}

fn view(text: &str, cursor: i32, anchor: i32) -> FieldView<'_> {
    FieldView {
        text,
        cursor: offset(cursor),
        anchor: offset(anchor),
    }
}

fn shown(text: &str, cursor: usize) -> FieldEdit {
    FieldEdit {
        accepted: true,
        text: text.into(),
        cursor: i32::try_from(cursor).unwrap_or(i32::MAX),
    }
}

/// `None` is a key that is no text: the TextInput handles it itself.
fn to_slint(edit: Option<funput_desktop::FieldEdit>) -> FieldEdit {
    edit.map_or_else(FieldEdit::default, |edit| shown(&edit.text, edit.cursor))
}

fn moment(there: Option<(String, usize)>) -> FieldEdit {
    there.map_or_else(FieldEdit::default, |(text, cursor)| shown(&text, cursor))
}

#[cfg(test)]
mod tests {
    use super::unix_lines;

    #[test]
    fn a_paste_keeps_its_caret_when_line_breaks_shrink() {
        let text = "một\r\nhai\r\nba";
        let caret = "một\r\nhai".len();
        let (clean, at) = unix_lines(text, caret).expect("there were some");
        assert_eq!(clean, "một\nhai\nba");
        assert_eq!(&clean[..at], "một\nhai");
        assert_eq!(unix_lines("một\nhai", 0), None);
    }
}
