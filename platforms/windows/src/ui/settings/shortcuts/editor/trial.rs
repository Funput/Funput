//! "Gõ thử": the open row, tried out in the window that edits it.

use std::cell::RefCell;

use funput_desktop::Trial;
use slint::ComponentHandle;

use super::super::{settle, with};
use super::read;
use crate::shared::shell;
use crate::ui::trial::press;
use crate::{SettingsWindow, Shortcuts};

thread_local! {
    /// Started at the first key: it takes the whole table, so not once per row opened.
    static TRIAL: RefCell<Option<Trial>> = const { RefCell::new(None) };
}

/// Something it depends on changed: the next key starts another.
pub(in crate::ui::settings::shortcuts) fn clear(window: &SettingsWindow) {
    TRIAL.set(None);
    window.global::<Shortcuts>().set_trial("".into());
}

pub(in crate::ui::settings::shortcuts) fn key(window: &SettingsWindow, text: &str) {
    settle(window);
    TRIAL.with_borrow_mut(|trial| {
        let trial = trial.get_or_insert_with(|| start(window));
        if press(trial, text) {
            window.global::<Shortcuts>().set_trial(trial.text().into());
        }
    });
}

/// A new row is in it too, though not yet in the table.
fn start(window: &SettingsWindow) -> Trial {
    let mut settings = shell::snapshot();
    if with(|page| page.open.is_none()) {
        settings.shortcuts.push(read(window));
    }
    Trial::new(settings)
}
