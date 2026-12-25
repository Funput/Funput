//! The Settings window: opened once per process, filled, and kept in step.

mod callbacks;
mod overview;
mod populate;
mod shortcuts;

use std::cell::RefCell;

use slint::{CloseRequestResponse, ComponentHandle, Weak};

use crate::shared::commands;
use crate::shared::packaged;
use crate::ui::{common, system_accent};
use crate::{Look, SettingsWindow, Theme, UpdateState};

use populate::populate;

thread_local! {
    static WINDOW: RefCell<Option<Weak<SettingsWindow>>> = const { RefCell::new(None) };
}

pub(super) fn open() {
    if let Some(window) = current() {
        system_accent::apply(&window.global::<Theme>());
        populate(&window);
        let _ = window.show();
        return;
    }

    let window = SettingsWindow::new().expect("create settings window");
    system_accent::apply(&window.global::<Theme>());
    window.global::<Look>().set_motion(common::look::motion());
    populate(&window);
    callbacks::wire(&window);
    let weak = window.as_weak();
    window.window().on_close_requested(move || {
        if let Some(window) = weak.upgrade() {
            shortcuts::settle(&window);
        }
        CloseRequestResponse::HideWindow
    });
    let _ = window.show();
    common::look::tint_caption(&window);
    common::center_on_open(&window);
    common::set_icon_per_monitor(&window);
    WINDOW.with(|cell| *cell.borrow_mut() = Some(window.as_weak()));
    if let Ok(tab) = std::env::var("FUNPUT_SETTINGS_ACTIVE")
        && !tab.is_empty()
    {
        window.set_active(remap_tab(&tab).into());
    }
}

/// Map legacy tab ids so tray/CC deep-links from older builds still land.
fn remap_tab(tab: &str) -> &str {
    match tab {
        "general" | "apps" => "overview",
        "typing" | "input" | "smart" => "vietnamese",
        "keyboard" => "english",
        "data" | "about" => "funput",
        other => other,
    }
}

/// Keep the EN/VI slider on the hook's state while the window is open; see
/// [`common::follow_vi_en`].
pub(super) fn follow_vi_en() -> Option<slint::Timer> {
    current().map(|window| common::follow_vi_en(&window, overview::show_vi_en))
}

fn current() -> Option<SettingsWindow> {
    WINDOW.with(|cell| cell.borrow().as_ref().and_then(Weak::upgrade))
}

/// Reflect an asynchronous updater step if Settings is still open.
pub(crate) fn set_update_state(state: UpdateState, version: &str, error: &str) {
    if let Some(window) = current() {
        callbacks::show_update(&window, state, version, error);
    }
}

pub(super) fn open_and_check_updates() {
    open();
    if let Some(window) = current() {
        window.set_active("funput".into());
    }
    if !packaged::is_packaged() {
        commands::check_for_updates();
    }
}

#[cfg(test)]
mod tests {
    use super::remap_tab;

    #[test]
    fn a_page_that_moved_still_opens() {
        let dock = include_str!("../../../ui/shell/dock.slint");
        for old in [
            "general",
            "apps",
            "typing",
            "input",
            "smart",
            "keyboard",
            "data",
            "about",
            "overview",
            "shortcuts",
        ] {
            let tab = remap_tab(old);
            assert!(
                dock.contains(&format!("id: \"{tab}\"")),
                "{old} opens {tab}"
            );
        }
    }
}
