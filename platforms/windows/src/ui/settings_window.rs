//! Settings window creation, state population, and external update state.

use std::cell::RefCell;

use slint::{ComponentHandle, Weak};

use super::models;
use super::settings_callbacks;
use crate::shared::packaged::{self, STORE_UPDATE_MESSAGE};
use crate::shared::{commands, shell};
use crate::ui::{common, recorder, system_accent};
use crate::{SettingsWindow, Theme};

thread_local! {
    static WINDOW: RefCell<Option<Weak<SettingsWindow>>> = const { RefCell::new(None) };
}

pub(super) fn open() {
    if let Some(window) = current() {
        system_accent::apply(&window.global::<Theme>());
        populate(&window);
        let _ = window.show();
        schedule_backdrop(window.as_weak());
        return;
    }

    let window = SettingsWindow::new().expect("create settings window");
    system_accent::apply(&window.global::<Theme>());
    populate(&window);
    settings_callbacks::wire(&window);
    let _ = window.show();
    schedule_backdrop(window.as_weak());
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
        "input" | "smart" => "typing",
        "general" | "apps" => "overview",
        other => other,
    }
}

/// Request a DWM backdrop once the loop has created the native window, then reveal
/// it by flipping the window to a transparent background. Deferred because the raw
/// handle is only valid after an event-loop turn, and the window must be created
/// opaque so Slint does not request a DirectComposition surface (which ignores Mica).
fn schedule_backdrop(weak: Weak<SettingsWindow>) {
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(window) = weak.upgrade() {
            let active = crate::ui::mica::apply(window.window());
            window.global::<Theme>().set_mica(active);
        }
    });
}

/// Keep the EN/VI switch on the hook's state while the window is open; see
/// [`common::follow_vi_en`].
pub(super) fn follow_vi_en() -> Option<slint::Timer> {
    current().map(|window| common::follow_vi_en(&window, SettingsWindow::set_vi_enabled))
}

fn current() -> Option<SettingsWindow> {
    WINDOW.with(|cell| cell.borrow().as_ref().and_then(Weak::upgrade))
}

pub(super) fn populate(window: &SettingsWindow) {
    let settings = shell::snapshot();
    window.set_method(settings.method.id().into());
    window.set_tone_style(settings.tone_style.id().into());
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
    window.set_ctrl_seals_word(settings.ctrl_seals_word);
    window.set_vi_enabled(settings.enabled);
    window.set_smart_restore(settings.smart_restore);
    window.set_eager_restore(settings.eager_restore);
    window.set_spell_check(settings.spell_check);
    window.set_auto_capitalize(settings.auto_capitalize);
    settings_callbacks::show_bracket_vowels(window, settings.bracket_vowels);
    settings_callbacks::show_extra_onsets(window, settings.extra_onsets);
    window.set_auto_english_layout(settings.auto_english_on_foreign_layout);
    window.set_remember_per_app(settings.app_language_memory_enabled);
    window.set_launch_at_login(settings.launch_at_login);
    window.set_version(env!("CARGO_PKG_VERSION").into());
    // A Store build parks the About pane in `store`: message only, no actions.
    let (state, message) = if packaged::is_packaged() {
        (packaged::STORE_UPDATE_STATE, STORE_UPDATE_MESSAGE)
    } else {
        ("idle", "")
    };
    window.set_update_state(state.into());
    window.set_update_version("".into());
    window.set_update_message(message.into());
    window.set_shortcuts(models::shortcuts(shell::listed_shortcuts()));
    window.set_shortcuts_enabled(settings.shortcuts_enabled);
    window.set_shortcut_smart_case(settings.shortcut_smart_case);
    window.set_shortcuts_in_english(settings.shortcuts_in_english);
    window.set_shortcut_on_enter(settings.shortcut_on_enter);
    window.set_shortcut_on_tab(settings.shortcut_on_tab);
    window.set_can_add_shortcut(commands::can_add_shortcut());
}

/// Reflect an asynchronous updater step if Settings is still open.
pub(crate) fn set_update_state(state: &str, version: &str, message: &str) {
    if let Some(window) = current() {
        window.set_update_state(state.into());
        window.set_update_version(version.into());
        window.set_update_message(message.into());
    }
}

pub(super) fn open_and_check_updates() {
    open();
    if let Some(window) = current() {
        window.set_active("about".into());
    }
    if !packaged::is_packaged() {
        commands::check_for_updates();
    }
}
