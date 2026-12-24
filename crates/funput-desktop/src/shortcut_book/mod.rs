//! The gõ tắt table as a window shows it: in reading order, by first letter, searched
//! without tone marks, with what is worth knowing about each row.
//!
//! The rows themselves stay with [`crate::ShellState`]. The book keeps only what it
//! works out from them, one [`Entry`] per stored row, so a search reads prepared text
//! and an edit prepares one row again rather than the whole table. Every method that
//! follows a change takes the table as it stands after it.

mod entry;
mod history;
mod search;

use funput_config::Shortcut;

use crate::{ShortcutNote, shortcut_notes};
use entry::Entry;
pub use history::{History, Step};
pub use search::{fold, locate};

/// Which rows a page shows when nothing is searched for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Shelf {
    #[default]
    All,
    /// Rows whose content is a passage rather than a few words.
    Long,
    /// Rows with a [`ShortcutNote`] that says they never expand.
    Flagged,
}

/// One line of the page: a heading, or the row stored at that index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    Letter(char),
    Row(usize),
}

#[derive(Debug, Default)]
pub struct ShortcutBook {
    /// By stored index, like the table.
    entries: Vec<Entry>,
    notes: Vec<ShortcutNote>,
    /// Stored indexes in reading order.
    order: Vec<usize>,
}

impl ShortcutBook {
    pub fn new(rows: &[Shortcut]) -> Self {
        let mut book = Self {
            entries: rows.iter().map(Entry::new).collect(),
            ..Self::default()
        };
        book.settle(rows);
        book
    }

    /// The row at `index` is new; those stored after it moved down.
    pub fn inserted(&mut self, index: usize, rows: &[Shortcut]) {
        self.entries.insert(index, Entry::new(&rows[index]));
        self.settle(rows);
    }

    /// The row at `index` reads differently.
    pub fn replaced(&mut self, index: usize, rows: &[Shortcut]) {
        self.entries[index] = Entry::new(&rows[index]);
        self.settle(rows);
    }

    /// The row that was at `index` is gone.
    pub fn removed(&mut self, index: usize, rows: &[Shortcut]) {
        self.entries.remove(index);
        self.settle(rows);
    }

    /// What concerns the whole table: the order, and which rows repeat another.
    fn settle(&mut self, rows: &[Shortcut]) {
        debug_assert_eq!(self.entries.len(), rows.len());
        self.notes = shortcut_notes(rows);
        self.order.clear();
        self.order.extend(0..self.entries.len());
        // Equal triggers keep stored order: the one that fires above its repeat.
        let entries = &self.entries;
        self.order
            .sort_by(|&a, &b| entries[a].place().cmp(&entries[b].place()));
    }

    pub fn note(&self, index: usize) -> &ShortcutNote {
        &self.notes[index]
    }

    pub fn is_long(&self, index: usize) -> bool {
        self.entries[index].long
    }

    /// How many rows are on `shelf`.
    pub fn count(&self, shelf: Shelf) -> usize {
        (0..self.entries.len())
            .filter(|&index| self.is_on(shelf, index))
            .count()
    }

    fn is_on(&self, shelf: Shelf, index: usize) -> bool {
        match shelf {
            Shelf::All => true,
            Shelf::Long => self.is_long(index),
            Shelf::Flagged => self.notes[index].error.is_some(),
        }
    }

    /// The rows of `shelf` in reading order, under a heading for each first letter.
    pub fn browse(&self, shelf: Shelf) -> Vec<Line> {
        let mut lines = Vec::with_capacity(self.order.len() + 32);
        let mut letter = None;
        for &index in self.order.iter().filter(|&&i| self.is_on(shelf, i)) {
            let next = self.entries[index].letter;
            if letter.replace(next) != Some(next) {
                lines.push(Line::Letter(next));
            }
            lines.push(Line::Row(index));
        }
        lines
    }

    /// The rows matching `query`, a [`fold`]ed text, best first: the trigger itself, then
    /// triggers that begin with it, then those that hold it, then the content.
    pub fn search(&self, query: &str) -> Vec<Line> {
        let mut found: Vec<_> = self
            .order
            .iter()
            .filter_map(|&index| Some((self.entries[index].rank(query)?, index)))
            .collect();
        found.sort_by_key(|&(rank, _)| rank); // stable: reading order within a rank
        found.into_iter().map(|(_, row)| Line::Row(row)).collect()
    }
}

#[cfg(test)]
mod tests;
