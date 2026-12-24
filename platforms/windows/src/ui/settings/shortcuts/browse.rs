//! Moving about the list: which rows it has, and which one is open.

use funput_desktop::Shelf;
use slint::{ComponentHandle, Model, ModelRc};

use super::{editor, settle, with};
use crate::{SettingsWindow, Shortcuts};

/// Show the list as it now is.
pub(super) fn refresh(window: &SettingsWindow) {
    let page = window.global::<Shortcuts>();
    let (list, can_undo) = with(|page| (page.list.clone(), !page.history.is_empty()));
    let shelves = [Shelf::All, Shelf::Long, Shelf::Flagged];
    page.set_can_undo(can_undo);
    page.set_shelf(list.shelf() as i32);
    page.set_shelf_counts(ModelRc::from(shelves.map(|s| list.count(s) as i32)));
    page.set_found(list.row_count() as i32);
    page.set_letters(list.letters());
}

/// Scroll to the open row.
pub(super) fn reveal(window: &SettingsWindow) {
    let line = with(|page| page.open.and_then(|index| page.list.position(index)));
    if let Some(line) = line {
        reveal_line(window, line);
    }
}

fn reveal_line(window: &SettingsWindow, line: usize) {
    let page = window.global::<Shortcuts>();
    page.set_reveal_line(line as i32);
    page.set_reveal(page.get_reveal().wrapping_add(1));
}

/// Leave the open row, saving it, for the one at `index` or for the new one.
pub(super) fn go_to(window: &SettingsWindow, index: Option<usize>) {
    settle(window);
    with(|page| {
        if page.open.is_none() && index.is_some() {
            page.draft = editor::read(window);
        }
    });
    editor::open(window, index);
    reveal(window);
}

pub(super) fn step(window: &SettingsWindow, by: i32) {
    let next = with(|page| {
        let here = page.open.and_then(|index| page.list.position(index));
        match here {
            Some(line) => page.list.near((line as i32).saturating_add(by), by),
            None => page.list.near(by - 1, by),
        }
    });
    if next.is_some() {
        go_to(window, next);
    }
}

pub(super) fn search(window: &SettingsWindow) {
    let query = window.global::<Shortcuts>().get_query();
    with(|page| page.list.clone()).search(&query);
    refresh(window);
    reveal_line(window, 0); // the best match
}

pub(super) fn pick_shelf(window: &SettingsWindow, shelf: Shelf) {
    with(|page| page.list.clone()).pick_shelf(shelf);
    refresh(window);
    reveal_line(window, 0);
    reveal(window);
}

pub(super) fn add(window: &SettingsWindow) {
    if with(|page| page.open.is_some()) {
        go_to(window, None);
    }
    let page = window.global::<Shortcuts>();
    page.set_focus_trigger(page.get_focus_trigger().wrapping_add(1));
}
