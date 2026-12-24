//! Undo inside one text field.
//!
//! The toolkit's own undo replays edits by position, and composition rewrites the text
//! without telling it, so replaying one could land in the middle of a letter. This keeps
//! the text itself instead.

/// Steps remembered; the oldest go first.
const DEPTH: usize = 100;

/// What is about to happen to the field. Keys of the same kind in a row are one step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// A letter of a word.
    Letter,
    /// What ends one: the next letter starts a new step.
    Space,
    Erase,
    /// Anything else, always a step of its own: a paste, a cut, a line break.
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Moment {
    text: String,
    cursor: usize,
}

#[derive(Debug, Default)]
pub struct FieldUndo {
    past: Vec<Moment>,
    future: Vec<Moment>,
    last: Option<Change>,
}

impl FieldUndo {
    /// Remember the field as it is before `change`.
    pub fn record(&mut self, change: Change, text: &str, cursor: usize) {
        let goes_on = match change {
            Change::Letter => self.last == Some(Change::Letter),
            Change::Space => matches!(self.last, Some(Change::Letter | Change::Space)),
            Change::Erase => self.last == Some(Change::Erase),
            Change::Other => false,
        };
        self.last = Some(change);
        self.future.clear();
        if goes_on {
            return;
        }
        if self.past.len() == DEPTH {
            self.past.remove(0);
        }
        self.past.push(Moment {
            text: text.into(),
            cursor,
        });
    }

    /// The caret was put somewhere else: what is typed there is another step.
    pub fn pause(&mut self) {
        self.last = None;
    }

    /// The text and caret to go back to, or `None` at the beginning.
    pub fn undo(&mut self, text: &str, cursor: usize) -> Option<(String, usize)> {
        self.last = None;
        turn_back(&mut self.past, &mut self.future, text, cursor)
    }

    pub fn redo(&mut self, text: &str, cursor: usize) -> Option<(String, usize)> {
        self.last = None;
        turn_back(&mut self.future, &mut self.past, text, cursor)
    }

    /// The field now holds something else.
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

/// Take the last moment of `from` that differs from the field, leaving the field as it
/// is in `to`. A key that turned out to change nothing left one that does not differ.
fn turn_back(
    from: &mut Vec<Moment>,
    to: &mut Vec<Moment>,
    text: &str,
    cursor: usize,
) -> Option<(String, usize)> {
    let there = loop {
        let moment = from.pop()?;
        if moment.text != text {
            break moment;
        }
    };
    to.push(Moment {
        text: text.into(),
        cursor,
    });
    Some((there.text, there.cursor))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Type `typed` at the end of `text`, recording as a field does.
    fn typing(undo: &mut FieldUndo, text: &mut String, typed: &str) {
        for c in typed.chars() {
            let change = if c == ' ' {
                Change::Space
            } else {
                Change::Letter
            };
            undo.record(change, text, text.len());
            text.push(c);
        }
    }

    #[test]
    fn typing_goes_back_a_word_at_a_time_and_forward_again() {
        let (mut undo, mut text) = (FieldUndo::default(), String::new());
        typing(&mut undo, &mut text, "chuyển khoản");
        let (one, at) = undo.undo(&text, text.len()).expect("a word");
        assert_eq!((one.as_str(), at), ("chuyển ", one.len()));
        let (none, at) = undo.undo(&one, one.len()).expect("the first word");
        assert_eq!((none.as_str(), at), ("", 0));
        assert_eq!(undo.undo("", 0), None);
        assert_eq!(undo.redo("", 0).expect("forward").0, "chuyển ");
        assert_eq!(undo.redo(&one, 0).expect("forward").0, text);
        assert_eq!(undo.redo(&text, 0), None);
    }

    #[test]
    fn a_change_forgets_what_was_undone() {
        let (mut undo, mut text) = (FieldUndo::default(), String::new());
        typing(&mut undo, &mut text, "a b");
        undo.undo(&text, 3).expect("a word");
        undo.record(Change::Other, "a ", 2);
        assert_eq!(undo.redo("a x", 3), None);
    }

    #[test]
    fn a_key_that_changed_nothing_is_not_a_step() {
        let mut undo = FieldUndo::default();
        undo.record(Change::Other, "a", 1);
        undo.record(Change::Other, "ab", 2);
        assert_eq!(undo.undo("ab", 2), Some(("a".into(), 1)));
    }

    #[test]
    fn moving_the_caret_starts_a_new_step() {
        let mut undo = FieldUndo::default();
        undo.record(Change::Letter, "", 0);
        undo.pause();
        undo.record(Change::Letter, "a", 0);
        assert_eq!(undo.undo("ba", 1), Some(("a".into(), 0)));
    }
}
