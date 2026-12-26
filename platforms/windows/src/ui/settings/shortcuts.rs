//! "Gõ tắt": the table in a list, one row of it open beside. Made for thousands of rows,
//! so nothing here copies the table: the list hands over the lines on screen, and an
//! edit touches the row it is about.
//!
//! [`list`] is the list and [`browse`] moves about it, [`editor`] is the open row, [`table`]
//! changes the table. This file holds what they share and wires the page to them.

mod browse;
mod editor;
mod how;
mod list;
mod table;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use funput_config::Shortcut;
use funput_desktop::{History, Shelf};
use slint::{ComponentHandle, ModelRc, Timer};

use crate::shared::{commands, shell};
use crate::{SettingsWindow, Shortcuts};

use super::overview;
pub(super) use table::{imported, importing};

/// How long typing has to pause before the row is saved.
const PAUSE: Duration = Duration::from_millis(400);

#[derive(Default)]
struct Page {
    list: Rc<list::Listing>,
    history: History,
    /// The row that is open, or `None` while a new one is being written.
    open: Option<usize>,
    /// A new row put aside to look at another.
    draft: Shortcut,
    /// Runs while an edit waits to be saved.
    pause: Timer,
}

thread_local! {
    static PAGE: RefCell<Page> = RefCell::new(Page::default());
}

/// Not to be called while Slint is being told something that may ask a question back.
fn with<R>(f: impl FnOnce(&mut Page) -> R) -> R {
    PAGE.with(|page| f(&mut page.borrow_mut()))
}

/// The page came up: read the table, which an import may have changed since.
fn show(window: &SettingsWindow) {
    let page = window.global::<Shortcuts>();
    page.set_enabled(shell::read(|s| s.shortcuts_enabled));
    page.set_how(how::show());
    let list = with(|page| page.list.clone());
    shell::with_shortcuts(|rows| list.rebuild(rows));
    let open = with(|page| page.open).filter(|&index| list.position(index).is_some());
    page.set_lines(ModelRc::from(list.clone()));
    browse::refresh(window);
    editor::open(window, open.or_else(|| list.first()));
    // Once the list is laid out, and so knows its height.
    let weak = window.as_weak();
    Timer::single_shot(Duration::ZERO, move || {
        if let Some(window) = weak.upgrade() {
            browse::reveal(&window);
        }
    });
}

/// Save what is waiting for a pause, now. For when there may not be one.
pub(super) fn settle(window: &SettingsWindow) {
    let waiting = with(|page| {
        let waiting = page.pause.running();
        page.pause.stop();
        waiting
    });
    if waiting {
        table::save(window);
    }
}

pub(super) fn wire(window: &SettingsWindow) {
    /// `page.on_x(…)` for a function that takes the window, and what the callback does.
    macro_rules! on {
        ($on:ident, |$window:ident $(, $arg:ident)*| $body:expr) => {{
            let weak = window.as_weak();
            window.global::<Shortcuts>().$on(move |$($arg),*| {
                if let Some($window) = &weak.upgrade() {
                    $body;
                }
            });
        }};
    }
    on!(on_shown, |window| show(window));
    on!(on_left, |window| {
        settle(window);
        // "Tổng quan" shows how many there are, and the switch.
        overview::show(window);
    });
    on!(on_settle, |window| settle(window));
    on!(on_set_enabled, |window, on| {
        commands::set_shortcuts_enabled(on);
        window.global::<Shortcuts>().set_enabled(on);
        editor::trial::clear(window);
    });
    on!(on_press_how, |window, index| {
        how::press(window, index as usize);
        editor::trial::clear(window);
    });
    on!(on_undo, |window| table::undo(window));
    on!(on_search, |window| browse::search(window));
    on!(on_pick_shelf, |window, index| {
        let shelf = [Shelf::All, Shelf::Long, Shelf::Flagged];
        browse::pick_shelf(window, shelf[(index as usize).min(2)]);
    });
    on!(on_open_row, |window, index| browse::go_to(
        window,
        usize::try_from(index).ok()
    ));
    on!(on_move, |window, by| browse::step(window, by));
    on!(on_add, |window| browse::add(window));
    on!(on_edited, |window| editor::edited(window));
    on!(on_save, |window| table::save(window));
    on!(on_remove, |window| table::remove(window));
    on!(on_try_key, |window, key| editor::trial::key(window, &key));
}
