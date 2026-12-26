//! The gõ tắt (text expansion) table.
//!
//! A row enters the table whole and is replaced whole: what is being typed in a
//! Settings window stays in that window until it makes a complete row, so nothing half
//! typed can reach the engine or the disk. Which rows the engine gets is [`check`]'s
//! answer.
//!
//! Every index here is a row's place in storage, oldest first. A window lists the
//! table in its own order; see [`crate::ShortcutBook`].

mod check;

use funput_config::Shortcut;

use super::ShellState;
use super::config::push_shortcuts;
pub(in crate::shell) use check::firing;
pub use check::{ShortcutNote, shortcut_notes};

impl ShellState {
    /// Whether English mode still has gõ tắt to do. A layout suspension vetoes it —
    /// an expansion injected into a CJK IME corrupts its text exactly as composition
    /// would — and so does an empty table, which leaves English mode exactly as it
    /// was for the users who have no shortcuts at all.
    pub(super) fn english_shortcuts_active(&self) -> bool {
        !self.layout_suspended
            && self.settings.shortcuts_enabled
            && self.settings.shortcuts_in_english
            && !self.settings.shortcuts.is_empty()
    }

    /// Let Enter expand a gõ tắt trigger before it goes on. Read by the hook at each
    /// Enter, so it needs no engine config of its own.
    pub fn set_shortcut_on_enter(&mut self, on: bool) {
        self.settings.shortcut_on_enter = on;
        self.save();
    }

    /// Let Tab expand a gõ tắt trigger before it goes on.
    pub fn set_shortcut_on_tab(&mut self, on: bool) {
        self.settings.shortcut_on_tab = on;
        self.save();
    }

    /// Put `row` at `index`, moving the rows after it down; past the end it goes last.
    /// A new row goes last, so that a repeat of an older one is the one that does not
    /// fire. Only taking a removal back needs another place.
    pub fn insert_shortcut(&mut self, index: usize, row: Shortcut) {
        let index = index.min(self.settings.shortcuts.len());
        self.settings.shortcuts.insert(index, row);
        self.commit_shortcuts();
    }

    /// Replace the row at `index`, returning the one it held. `None`, and nothing
    /// written, when there is no such row or it already reads so.
    pub fn replace_shortcut(&mut self, index: usize, row: Shortcut) -> Option<Shortcut> {
        let held = self.settings.shortcuts.get_mut(index)?;
        if *held == row {
            return None;
        }
        let before = std::mem::replace(held, row);
        self.commit_shortcuts();
        Some(before)
    }

    /// Take the row at `index` out of the table and return it.
    pub fn remove_shortcut(&mut self, index: usize) -> Option<Shortcut> {
        if index >= self.settings.shortcuts.len() {
            return None;
        }
        let row = self.settings.shortcuts.remove(index);
        self.commit_shortcuts();
        Some(row)
    }

    /// Replace the whole table: taking an import back.
    pub fn replace_shortcuts(&mut self, rows: Vec<Shortcut>) {
        self.settings.shortcuts = rows;
        self.commit_shortcuts();
    }

    fn commit_shortcuts(&mut self) {
        push_shortcuts(&mut self.engine, &self.settings.shortcuts);
        self.save();
    }
}
