//! What the user picks: the two charsets, the file to look at, and which way round.

use super::Session;
use crate::casing::Casing;
use crate::{at, clamp};

/// The document as it was before [`Session::turn`], and the charsets that turned it.
pub(super) struct Turned {
    input: String,
    casing: Casing,
    source: usize,
    target: usize,
}

impl Session {
    /// Clamped on the way in, not on the way out: [`View::target`](super::View::target)
    /// is a position a shell feeds straight back into its own menu, so it has to be one
    /// that exists. A host storing the index across releases is exactly why `ALL` is
    /// append-only.
    pub fn set_target(&mut self, index: usize) {
        self.target = clamp(index);
    }

    /// The source picker was used.
    ///
    /// The same picker serves a pasted paragraph and a file on screen, so it has to land
    /// on whichever one is showing. Getting this wrong is invisible: it writes into the
    /// slot nobody can see.
    pub fn pick_source(&mut self, index: Option<usize>) {
        match self.open_index() {
            Some(open) => self.files[open].charset = index.map(at),
            None => self.source = index.map(clamp),
        }
    }

    /// A row's own picker, in the batch shape. `row` counts from the whole batch,
    /// not from the window.
    pub fn pick_row_source(&mut self, row: usize, index: usize) {
        if let Some(entry) = self.files.get_mut(row) {
            entry.charset = Some(at(index));
        }
    }

    /// Look at one file of a batch, or at none. The view then shows it the way it shows a
    /// file that came alone; the batch itself stays as it is.
    pub fn focus(&mut self, row: Option<usize>) {
        self.focus = row.filter(|&row| row < self.files.len());
    }

    /// The pasted text was corrected by hand. It is still the same document, so what was
    /// picked for it stays, unless there was nothing in it.
    pub fn amend_input(&mut self, text: String) {
        if self.input.is_empty() {
            self.set_input(text);
        } else {
            self.input = text;
            self.turned = None;
        }
    }

    /// Turn a pasted text round: the result becomes the document, read as what it was
    /// written as, and goes back to what it came from.
    ///
    /// A second turn brings back the very document of before the first one, letters that
    /// the first one could not spell included. Does nothing to files.
    pub fn turn(&mut self) {
        let (true, Some(source)) = (self.files.is_empty(), self.source) else {
            return;
        };
        let before = self.turned.take().filter(|before| {
            self.casing.is_empty() && before.source == self.target && before.target == source
        });
        let now = match before {
            Some(before) => (before.input, before.casing),
            None => match self.result_text() {
                Some(text) => (text, self.casing.emptied()),
                None => return,
            },
        };
        self.turned = Some(Turned {
            input: std::mem::replace(&mut self.input, now.0),
            casing: std::mem::replace(&mut self.casing, now.1),
            source,
            target: self.target,
        });
        self.source = Some(self.target);
        self.target = source;
    }
}
