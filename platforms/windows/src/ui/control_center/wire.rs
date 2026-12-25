//! Control Center callback wiring.

use slint::ComponentHandle;

use crate::shared::{commands, shell};
use crate::ui::models::METHODS;
use crate::ui::quick::{Choice, Key};
use crate::{ControlCenterWindow, Page};

use super::exit;
use super::quick::{CHOICES, KEYS};

pub(super) fn attach(window: &ControlCenterWindow) {
    let weak = window.as_weak();
    window.on_toggle_enabled(move |on| {
        shell::set_enabled(on);
        if let Some(w) = weak.upgrade() {
            show_vi_en(&w, on);
        }
    });

    let weak = window.as_weak();
    window.on_pick_method(move |index| {
        let Some(method) = METHODS.get(index as usize) else {
            return;
        };
        commands::set_method(*method);
        if let Some(w) = weak.upgrade() {
            w.set_method(index);
        }
    });

    let weak = window.as_weak();
    window.on_press_key(move |index| {
        if let Some(w) = weak.upgrade() {
            Key::press(KEYS, &w.get_keys(), index as usize);
        }
    });

    let weak = window.as_weak();
    window.on_pick_option(move |index, option| {
        if let Some(w) = weak.upgrade() {
            Choice::pick(CHOICES, &w.get_choices(), index as usize, option as usize);
        }
    });

    window.on_open_key_page(|index| {
        if let Some(page) = KEYS.get(index as usize).and_then(|key| key.page) {
            exit::open_page(page);
        }
    });
    window.on_open_settings(|| exit::open_page(Page::Overview));
    window.on_dismiss(exit::dismiss);
}

/// Show VI/EN as `on`. Also what `common::follow_vi_en` calls when a hotkey flipped
/// it in the hook process.
pub(super) fn show_vi_en(window: &ControlCenterWindow, on: bool) {
    window.set_vietnamese(on);
}
