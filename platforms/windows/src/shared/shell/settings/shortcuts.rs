//! The gõ tắt table and its switches, for the Settings window.
//!
//! Every `index` below is a row's place in storage; the page lists them in another
//! order (see `funput_desktop::ShortcutBook`).

use funput_config::Shortcut;

use super::super::with;
use super::write;

/// Read the table where it is: with thousands of rows a copy per question adds up.
pub fn with_shortcuts<R>(f: impl FnOnce(&[Shortcut]) -> R) -> R {
    with(|s| f(s.shortcuts()))
}
pub fn set_shortcuts_enabled(on: bool) {
    write(|s| s.set_shortcuts_enabled(on));
}
pub fn set_shortcut_smart_case(on: bool) {
    write(|s| s.set_shortcut_smart_case(on));
}
pub fn set_shortcuts_in_english(on: bool) {
    write(|s| s.set_shortcuts_in_english(on));
}
pub fn set_shortcut_on_enter(on: bool) {
    write(|s| s.set_shortcut_on_enter(on));
}
pub fn set_shortcut_on_tab(on: bool) {
    write(|s| s.set_shortcut_on_tab(on));
}
pub fn insert_shortcut(index: usize, row: Shortcut) {
    write(|s| s.insert_shortcut(index, row));
}
/// The row that was there, or `None` when nothing changed.
pub fn replace_shortcut(index: usize, row: Shortcut) -> Option<Shortcut> {
    write(|s| s.replace_shortcut(index, row))
}
pub fn remove_shortcut(index: usize) -> Option<Shortcut> {
    write(|s| s.remove_shortcut(index))
}
pub fn replace_shortcuts(rows: Vec<Shortcut>) {
    write(|s| s.replace_shortcuts(rows));
}
