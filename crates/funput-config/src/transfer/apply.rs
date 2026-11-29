//! Merging an interchange document back into the settings (export lives in
//! [`super::export`]).
//!
//! Import is **non-destructive**: it overwrites the fields the file carries and
//! leaves everything else alone. Nothing is ever deleted — an absent field means
//! "no opinion", not "clear it". That rule is what makes importing a partial or
//! foreign file safe, so each branch below is a plain `if let Some(..)`.

use funput_core::shortcut::check_trigger;

use crate::settings::{
    ExtraOnsetLetters, FlipHotkey, Hotkey, Method, Settings, Shortcut, ToneStyle,
};

use super::document::{
    CURRENT_VERSION, ConfigDocument, PortableShortcut, Preferences, WindowsBlock,
};
use super::error::ImportSummary;

/// Merge `doc` into `s`, reporting what changed.
pub fn apply(s: &mut Settings, doc: &ConfigDocument) -> ImportSummary {
    let mut summary = ImportSummary {
        newer_version: doc.version > CURRENT_VERSION,
        ..Default::default()
    };
    if let Some(prefs) = &doc.preferences {
        apply_preferences(s, prefs);
    }
    if let Some(incoming) = &doc.shortcuts {
        merge_shortcuts(s, incoming, &mut summary);
    }
    if let Some(win) = doc.platform.as_ref().and_then(|p| p.windows.as_ref()) {
        apply_windows(s, win);
        summary.applied_platform = true;
    }
    summary
}

/// Unrecognised enum values leave the local preference untouched — a file from a
/// build with an input method this one lacks must not reset the user's choice.
fn apply_preferences(s: &mut Settings, prefs: &Preferences) {
    if let Some(m) = prefs.input_method.as_deref().and_then(Method::from_id) {
        s.method = m;
    }
    if let Some(t) = prefs.tone_style.as_deref().and_then(ToneStyle::from_id) {
        s.tone_style = t;
    }
    if let Some(v) = prefs.smart_english_restore {
        s.smart_restore = v;
    }
    if let Some(v) = prefs.eager_restore {
        s.eager_restore = v;
    }
    if let Some(v) = prefs.spell_check {
        s.spell_check = v;
    }
    if let Some(v) = prefs.auto_capitalize {
        s.auto_capitalize = v;
    }
    // Letters this build does not know are skipped rather than voiding the value, so
    // a newer build's extra letter cannot cost the user the ones known here.
    if let Some(letters) = prefs.extra_onsets.as_deref() {
        s.extra_onsets = ExtraOnsetLetters::from_id(letters);
    }
    if let Some(v) = prefs.shortcuts_enabled {
        s.shortcuts_enabled = v;
    }
    if let Some(v) = prefs.shortcut_smart_case {
        s.shortcut_smart_case = v;
    }
    if let Some(v) = prefs.shortcuts_in_english {
        s.shortcuts_in_english = v;
    }
    if let Some(v) = prefs.shortcut_on_enter {
        s.shortcut_on_enter = v;
    }
    if let Some(v) = prefs.shortcut_on_tab {
        s.shortcut_on_tab = v;
    }
    if let Some(v) = prefs.ctrl_seals_word {
        s.ctrl_seals_word = v;
    }
    if let Some(v) = prefs.bracket_vowels {
        s.bracket_vowels = v;
    }
}

/// Merge by `trigger`: a matching trigger takes the incoming expansion, a new one
/// is appended. Existing triggers absent from the file survive. A row whose
/// trigger can never fire is left out and counted, rather than stored dead.
fn merge_shortcuts(s: &mut Settings, incoming: &[PortableShortcut], summary: &mut ImportSummary) {
    for item in incoming {
        if check_trigger(&item.trigger).is_err() {
            summary.shortcuts_skipped += 1;
            continue;
        }
        if let Some(existing) = s.shortcuts.iter_mut().find(|sc| sc.trigger == item.trigger) {
            if existing.expansion != item.expansion {
                existing.expansion = item.expansion.clone();
                summary.shortcuts_updated += 1;
            }
        } else {
            s.shortcuts.push(Shortcut {
                trigger: item.trigger.clone(),
                expansion: item.expansion.clone(),
            });
            summary.shortcuts_added += 1;
        }
    }
}

fn apply_windows(s: &mut Settings, win: &WindowsBlock) {
    if let Some(h) = win.toggle_hotkey.as_deref().and_then(Hotkey::from_id) {
        s.toggle_hotkey = h;
    }
    if let Some(h) = win.flip_hotkey.as_deref().and_then(FlipHotkey::from_id) {
        s.flip_hotkey = h;
    }
    // Combos ride along explicitly: a file with a recorded combo restores it (and
    // it overrides the preset, matching the live settings semantics). A file
    // without combos leaves any locally recorded one untouched.
    if let Some(combo) = &win.toggle_combo {
        s.toggle_combo = Some(combo.clone());
    }
    if let Some(combo) = &win.flip_combo {
        s.flip_combo = Some(combo.clone());
    }
    // The switch is a plain preference, so it overwrites like the hotkeys above
    // rather than merging — and it is applied before the pins it governs, so an
    // import that turns the memory off cannot leave one in force for a keystroke.
    if let Some(on) = win.app_language_memory_enabled {
        s.app_language_memory_enabled = on;
    }
    // Both app sources merge by key with the local entry winning, so importing a
    // colleague's file never rewrites a choice this machine's user made. Newer
    // exports carry the memory directly; older ones only have the removed
    // exclusion list, whose ids mean "remembered as English".
    if let Some(memory) = &win.app_language_memory {
        for (id, &on) in memory {
            if !id.is_empty() {
                s.app_language_memory.entry(id.clone()).or_insert(on);
            }
        }
    }
    if let Some(apps) = &win.excluded_apps {
        s.remember_as_english(apps.iter().map(|app| app.id.clone()));
    }
}
