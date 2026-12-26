//! The list: which lines it has, and what each one shows. A line is made when it scrolls
//! into view and dropped when it leaves.

mod line;
mod walk;

use std::cell::{Ref, RefCell};

use funput_config::Shortcut;
use funput_desktop::{Line, Shelf, ShortcutBook, ShortcutNote, fold};
use slint::{Model, ModelNotify, ModelRc, ModelTracker, VecModel};

use crate::shared::shell;
use crate::{ShortcutLetter, ShortcutLine};

#[derive(Default)]
pub(super) struct Listing {
    state: RefCell<State>,
    notify: ModelNotify,
}

#[derive(Default)]
struct State {
    book: ShortcutBook,
    shelf: Shelf,
    /// Folded; blank when nothing is searched for.
    query: String,
    lines: Vec<Line>,
}

impl Listing {
    /// Change something about the list, then work out its lines again.
    fn update(&self, change: impl FnOnce(&mut State)) {
        let mut state = self.state.borrow_mut();
        change(&mut state);
        state.lines = if state.query.is_empty() {
            state.book.browse(state.shelf)
        } else {
            state.book.search(&state.query)
        };
        drop(state);
        self.notify.reset();
    }

    pub fn rebuild(&self, rows: &[Shortcut]) {
        self.update(|state| state.book = ShortcutBook::new(rows));
    }
    pub fn inserted(&self, index: usize, rows: &[Shortcut]) {
        self.update(|state| state.book.inserted(index, rows));
    }
    pub fn replaced(&self, index: usize, rows: &[Shortcut]) {
        self.update(|state| state.book.replaced(index, rows));
    }
    pub fn removed(&self, index: usize, rows: &[Shortcut]) {
        self.update(|state| state.book.removed(index, rows));
    }
    pub fn search(&self, query: &str) {
        self.update(|state| state.query = fold(query.trim()));
    }
    pub fn pick_shelf(&self, shelf: Shelf) {
        self.update(|state| state.shelf = shelf);
    }

    fn book(&self) -> Ref<'_, ShortcutBook> {
        Ref::map(self.state.borrow(), |state| &state.book)
    }
    pub fn shelf(&self) -> Shelf {
        self.state.borrow().shelf
    }
    pub fn count(&self, shelf: Shelf) -> usize {
        self.book().count(shelf)
    }
    pub fn note(&self, index: usize) -> ShortcutNote {
        self.book().note(index).clone()
    }

    /// The line the row at `index` is on, if it is listed.
    pub fn position(&self, index: usize) -> Option<usize> {
        let state = self.state.borrow();
        state.lines.iter().position(|l| *l == Line::Row(index))
    }
    /// The first row listed.
    pub fn first(&self) -> Option<usize> {
        self.near(0, 1)
    }
    /// The row on `line` or, if that is a heading, on the next one the way `by` goes.
    /// Past either end it is the last row there.
    pub fn near(&self, line: i32, by: i32) -> Option<usize> {
        walk::near(&self.state.borrow().lines, line, by)
    }
    /// The first letters, for a list that is in their order.
    pub fn letters(&self) -> ModelRc<ShortcutLetter> {
        ModelRc::new(VecModel::from(walk::letters(&self.state.borrow().lines)))
    }
}

impl Model for Listing {
    type Data = ShortcutLine;

    fn row_count(&self) -> usize {
        self.state.borrow().lines.len()
    }

    fn row_data(&self, line: usize) -> Option<ShortcutLine> {
        let state = self.state.borrow();
        let index = match *state.lines.get(line)? {
            Line::Letter(letter) => {
                return Some(ShortcutLine {
                    letter: letter.to_string().into(),
                    index: -1,
                    ..Default::default()
                });
            }
            Line::Row(index) => index,
        };
        let line = shell::with_shortcuts(|rows| Some(line::draw(rows.get(index)?, &state.query)))?;
        Some(ShortcutLine {
            index: index as i32,
            passage: state.book.is_long(index),
            flagged: state.book.note(index).error.is_some(),
            ..line
        })
    }

    fn model_tracker(&self) -> &dyn ModelTracker {
        &self.notify
    }
}
