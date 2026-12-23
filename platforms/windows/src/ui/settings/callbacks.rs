//! Settings callbacks and live model synchronization.

use slint::ComponentHandle;

use crate::shared::commands;
use crate::ui::{models, recorder};
use crate::{Overview, SettingsWindow, Typing};
use funput_config::{FlipHotkey, Hotkey, Method};

use super::overview;

mod about;
mod config;
mod content;
mod extra_onsets;
mod typing;

pub(super) use config::notice;
pub(super) use extra_onsets::show as show_extra_onsets;
pub(super) use typing::show as show_typing;

/// Show the typing method everywhere the window has it: "Tổng quan" and "Cách gõ".
pub(super) fn show_method(window: &SettingsWindow, method: Method) {
    window.global::<Typing>().set_method(method.id().into());
    window
        .global::<Overview>()
        .set_method(models::method_index(method));
}

pub(super) fn wire(window: &SettingsWindow) {
    let weak = window.as_weak();
    window.on_pick_hotkey(move |value| {
        if let Some(hotkey) = Hotkey::from_id(&value) {
            commands::set_toggle_hotkey(hotkey);
            if let Some(window) = weak.upgrade() {
                window.set_hotkey(value);
                window.set_hotkey_caps(models::caps(hotkey));
                window.set_hotkey_conflict(false);
            }
        }
    });

    let weak = window.as_weak();
    window.on_pick_flip_hotkey(move |value| {
        if let Some(hotkey) = FlipHotkey::from_id(&value) {
            commands::set_flip_hotkey(hotkey);
            if let Some(window) = weak.upgrade() {
                window.set_flip_hotkey(value);
                window.set_flip_hotkey_caps(models::flip_caps(hotkey));
                window.set_flip_hotkey_conflict(false);
            }
        }
    });

    let weak = window.as_weak();
    window.on_record_combo(move |kind, text, ctrl, alt, shift, win| {
        let Some(recorded) = recorder::record(&text, ctrl, alt, shift, win) else {
            return false; // no Ctrl/Alt/Win, or no VK for this key: the recorder shows the hint
        };
        let Some(window) = weak.upgrade() else {
            return false;
        };
        match kind.as_str() {
            "toggle" => {
                commands::set_toggle_combo(recorded.combo.clone());
                window.set_hotkey("custom".into());
                window.set_hotkey_caps(models::combo_caps(&recorded.combo));
                window.set_hotkey_conflict(recorded.system_conflict);
            }
            "flip" => {
                commands::set_flip_combo(recorded.combo.clone());
                window.set_flip_hotkey("custom".into());
                window.set_flip_hotkey_caps(models::combo_caps(&recorded.combo));
                window.set_flip_hotkey_conflict(recorded.system_conflict);
            }
            _ => return false,
        }
        true
    });

    window.on_set_ctrl_seals_word(commands::set_ctrl_seals_word);
    window.on_set_shortcuts_enabled(commands::set_shortcuts_enabled);
    window.on_set_shortcut_smart_case(commands::set_shortcut_smart_case);
    window.on_set_shortcuts_in_english(commands::set_shortcuts_in_english);
    window.on_set_shortcut_on_enter(commands::set_shortcut_on_enter);
    window.on_set_shortcut_on_tab(commands::set_shortcut_on_tab);

    overview::wire(window);
    content::wire(window);
    extra_onsets::wire(window);
    typing::wire(window);

    about::wire(window);
    config::wire(window);
}
