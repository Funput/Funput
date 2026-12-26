//! Settings → "Cách gõ": the typing method, where tones go, the smart switches, and
//! `[`/`]` as vowels in Advanced Telex. The extra onsets are in `extra_onsets`.

use slint::ComponentHandle;

use super::show_method;
use crate::shared::commands;
use crate::{BracketVowelsState, SettingsWindow, Typing};
use funput_config::{Method, Settings, ToneStyle};

pub(super) fn wire(window: &SettingsWindow) {
    let page = window.global::<Typing>();

    let weak = window.as_weak();
    page.on_pick_method(move |value| {
        if let (Some(window), Some(method)) = (weak.upgrade(), Method::from_id(&value)) {
            commands::set_method(method);
            show_method(&window, method);
        }
    });

    let weak = window.as_weak();
    page.on_pick_tone(move |value| {
        if let (Some(window), Some(tone)) = (weak.upgrade(), ToneStyle::from_id(&value)) {
            commands::set_tone_style(tone);
            window.global::<Typing>().set_tone_style(value);
        }
    });

    page.on_set_smart(commands::set_smart_restore);
    page.on_set_eager(commands::set_eager_restore);
    page.on_set_spell(commands::set_spell_check);
    page.on_set_auto_cap(commands::set_auto_capitalize);

    // Pushed back once saved, so the caption and the switch cannot drift.
    let weak = window.as_weak();
    window
        .global::<BracketVowelsState>()
        .on_set_enabled(move |on| {
            commands::set_bracket_vowels(on);
            if let Some(window) = weak.upgrade() {
                window.global::<BracketVowelsState>().set_enabled(on);
            }
        });
}

/// Show the page as `settings` stand, all but the method, which [`show_method`] shows
/// here and on "Tổng quan" together.
pub(in crate::ui::settings) fn show(window: &SettingsWindow, settings: &Settings) {
    let page = window.global::<Typing>();
    page.set_tone_style(settings.tone_style.id().into());
    page.set_smart_restore(settings.smart_restore);
    page.set_eager_restore(settings.eager_restore);
    page.set_spell_check(settings.spell_check);
    page.set_auto_capitalize(settings.auto_capitalize);
    window
        .global::<BracketVowelsState>()
        .set_enabled(settings.bracket_vowels);
}
