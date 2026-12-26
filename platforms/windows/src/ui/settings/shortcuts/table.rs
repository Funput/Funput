//! Changing the table, and showing what came of it.

use funput_config::Shortcut;
use funput_desktop::{Shelf, Step};
use slint::ComponentHandle;

use super::browse::{refresh, reveal};
use super::{editor, settle, show, with};
use crate::shared::shell;
use crate::{EditorState, SettingsWindow, Shortcuts};

/// Save the fields: into the open row, or as a new one. Nothing happens when what they
/// hold cannot be saved; the row keeps what it had.
pub(super) fn save(window: &SettingsWindow) {
    let row = editor::read(window);
    let open = with(|page| page.open);
    if shell::with_shortcuts(|rows| editor::check(rows, open, &row)).is_err() {
        return;
    }
    let Some(index) = open else {
        return save_new(window, row);
    };
    let Some(before) = shell::replace_shortcut(index, row) else {
        editor::judge(window, EditorState::Saved);
        return;
    };
    let list = with(|page| {
        page.history.push(Step::Replaced { index, before });
        page.list.clone()
    });
    shell::with_shortcuts(|rows| list.replaced(index, rows));
    refresh(window);
    editor::judge(window, EditorState::Saved);
    reveal(window);
}

fn save_new(window: &SettingsWindow, row: Shortcut) {
    let index = shell::with_shortcuts(<[_]>::len);
    shell::insert_shortcut(index, row);
    with(|page| {
        page.history.push(Step::Inserted { index });
        page.draft = Shortcut::default();
    });
    inserted(window, index);
}

/// Delete the open row, or drop the new one.
pub(super) fn remove(window: &SettingsWindow) {
    with(|page| page.pause.stop());
    let list = with(|page| page.list.clone());
    let Some(index) = with(|page| page.open) else {
        with(|page| page.draft = Shortcut::default());
        editor::open(window, list.first());
        return reveal(window);
    };
    if let Some(row) = shell::remove_shortcut(index) {
        with(|page| page.history.push(Step::Removed { index, row }));
        removed(window, index);
    }
}

/// Take the last change back.
pub(super) fn undo(window: &SettingsWindow) {
    settle(window);
    match with(|page| page.history.pop()) {
        None => {}
        Some(Step::Inserted { index }) => {
            shell::remove_shortcut(index);
            removed(window, index);
        }
        Some(Step::Removed { index, row }) => {
            shell::insert_shortcut(index, row);
            inserted(window, index);
        }
        Some(Step::Replaced { index, before }) => {
            shell::replace_shortcut(index, before);
            let list = with(|page| page.list.clone());
            shell::with_shortcuts(|rows| list.replaced(index, rows));
            refresh(window);
            open_listed(window, index);
        }
        Some(Step::Imported { before }) => {
            shell::replace_shortcuts(before);
            with(|page| page.open = None);
            show(window);
        }
    }
}

/// The row at `index` came into the table: open it.
fn inserted(window: &SettingsWindow, index: usize) {
    let list = with(|page| page.list.clone());
    shell::with_shortcuts(|rows| list.inserted(index, rows));
    refresh(window);
    open_listed(window, index);
}

/// The row that was at `index` left it: open the one now in its place.
fn removed(window: &SettingsWindow, index: usize) {
    let list = with(|page| page.list.clone());
    let line = list.position(index).unwrap_or(0);
    shell::with_shortcuts(|rows| list.removed(index, rows));
    refresh(window);
    editor::open(window, list.near(line as i32, 1));
    reveal(window);
}

/// Open a row the user just did something to, looking past a search that hides it.
fn open_listed(window: &SettingsWindow, index: usize) {
    let list = with(|page| page.list.clone());
    if list.position(index).is_none() {
        window.global::<Shortcuts>().set_query("".into());
        list.search("");
        list.pick_shelf(Shelf::All);
        refresh(window);
    }
    editor::open(window, Some(index));
    reveal(window);
}

/// A file is about to be read. Returns the table as it is, to give to [`imported`].
pub(in crate::ui::settings) fn importing(window: &SettingsWindow) -> Vec<Shortcut> {
    settle(window);
    window.global::<Shortcuts>().set_busy(true);
    shell::with_shortcuts(<[_]>::to_vec)
}

/// It has been, whether or not that went well.
pub(in crate::ui::settings) fn imported(window: &SettingsWindow, before: Vec<Shortcut>) {
    window.global::<Shortcuts>().set_busy(false);
    if shell::with_shortcuts(|rows| rows != before) {
        with(|page| page.history.push(Step::Imported { before }));
        show(window);
    }
}
