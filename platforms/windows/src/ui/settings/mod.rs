//! The Settings window: opened once per process, filled, and kept in step.

mod callbacks;
mod overview;
mod populate;
mod shortcuts;

use std::cell::RefCell;

use slint::winit_030::{EventResult, WinitWindowAccessor};
use slint::{CloseRequestResponse, ComponentHandle, Weak};

use crate::shared::commands;
use crate::shared::packaged;
use crate::ui::{common, recorder};
use crate::{English, Look, Page, SettingsWindow};

use populate::populate;

thread_local! {
    static WINDOW: RefCell<Option<Weak<SettingsWindow>>> = const { RefCell::new(None) };
}

pub(super) fn open(page: Page) {
    if let Some(window) = current() {
        populate(&window);
        window.set_active(page);
        let _ = window.show();
        return;
    }

    let window = SettingsWindow::new().expect("create settings window");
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
    common::set_icon(&window);
    watch(&window);
    WINDOW.with(|cell| *cell.borrow_mut() = Some(window.as_weak()));
    window.set_active(page);
}

/// The window's one filter for what Windows sends it.
fn watch(window: &SettingsWindow) {
    let weak = window.as_weak();
    window.window().on_winit_window_event(move |native, event| {
        common::follow_monitor(native, event);
        if weak
            .upgrade()
            .is_some_and(|w| w.global::<English>().get_recording())
        {
            recorder::tell_unheard(native, event);
        }
        EventResult::Propagate
    });
}

/// Keep the EN/VI slider on the hook's state while the window is open; see
/// [`common::follow_vi_en`].
pub(super) fn follow_vi_en() -> Option<slint::Timer> {
    current().map(|window| common::follow_vi_en(&window, overview::show_vi_en))
}

fn current() -> Option<SettingsWindow> {
    WINDOW.with(|cell| cell.borrow().as_ref().and_then(Weak::upgrade))
}

/// Say something inside the window. `danger` is for a failure the user has to read, not a
/// summary they can wave away.
fn notice(window: &SettingsWindow, title: &str, body: &str, danger: bool) {
    window.set_notice_title(title.into());
    window.set_notice_body(body.into());
    window.set_notice_danger(danger);
    window.set_notice_open(true);
}

/// Show where the updater is, if Settings is still open.
pub(crate) fn set_update_state(step: commands::UpdateStep) {
    if let Some(window) = current() {
        callbacks::show_update(&window, step);
    }
}

pub(super) fn open_and_check_updates() {
    open(Page::Funput);
    if !packaged::is_packaged() {
        commands::check_for_updates();
    }
}
