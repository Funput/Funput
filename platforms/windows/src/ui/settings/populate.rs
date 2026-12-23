//! Fill the Settings window from the settings as they stand now.

use slint::ComponentHandle;

use super::{callbacks, overview};
use crate::shared::packaged::{self, STORE_UPDATE_MESSAGE};
use crate::shared::{commands, shell};
use crate::ui::{models, recorder};
use crate::{About, SettingsWindow};
use funput_config::Settings;

pub(super) fn populate(window: &SettingsWindow) {
    let settings = shell::snapshot();
    overview::show(window);
    callbacks::show_method(window, settings.method);
    callbacks::show_typing(window, &settings);
    show_hotkeys(window, &settings);
    window.set_ctrl_seals_word(settings.ctrl_seals_word);
    callbacks::show_extra_onsets(window, settings.extra_onsets);
    window.set_shortcuts(models::shortcuts(shell::listed_shortcuts()));
    window.set_shortcuts_enabled(settings.shortcuts_enabled);
    window.set_shortcut_smart_case(settings.shortcut_smart_case);
    window.set_shortcuts_in_english(settings.shortcuts_in_english);
    window.set_shortcut_on_enter(settings.shortcut_on_enter);
    window.set_shortcut_on_tab(settings.shortcut_on_tab);
    window.set_can_add_shortcut(commands::can_add_shortcut());
    window
        .global::<About>()
        .set_version(env!("CARGO_PKG_VERSION").into());
    // A Store build parks the About pane in `store`: message only, no actions.
    let (state, message) = if packaged::is_packaged() {
        (packaged::STORE_UPDATE_STATE, STORE_UPDATE_MESSAGE)
    } else {
        ("idle", "")
    };
    show_update(window, state, "", message);
}

fn show_hotkeys(window: &SettingsWindow, settings: &Settings) {
    match &settings.toggle_combo {
        Some(combo) => {
            window.set_hotkey("custom".into());
            window.set_hotkey_caps(models::combo_caps(combo));
            window.set_hotkey_conflict(recorder::system_conflict(combo));
        }
        None => {
            window.set_hotkey(settings.toggle_hotkey.id().into());
            window.set_hotkey_caps(models::caps(settings.toggle_hotkey));
            window.set_hotkey_conflict(false);
        }
    }
    match &settings.flip_combo {
        Some(combo) => {
            window.set_flip_hotkey("custom".into());
            window.set_flip_hotkey_caps(models::combo_caps(combo));
            window.set_flip_hotkey_conflict(recorder::system_conflict(combo));
        }
        None => {
            window.set_flip_hotkey(settings.flip_hotkey.id().into());
            window.set_flip_hotkey_caps(models::flip_caps(settings.flip_hotkey));
            window.set_flip_hotkey_conflict(false);
        }
    }
}

/// Show where the updater is.
pub(super) fn show_update(window: &SettingsWindow, state: &str, version: &str, message: &str) {
    let about = window.global::<About>();
    about.set_update_state(state.into());
    about.set_update_version(version.into());
    about.set_update_message(message.into());
}
