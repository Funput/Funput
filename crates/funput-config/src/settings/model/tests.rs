//! The on-disk contract. These guard the one failure nobody notices until a user
//! reports it: a rename or a dropped `#[serde(default)]` that silently resets a
//! setting the next time the app starts.

use super::*;

/// A `settings.json` with every field populated, exactly as the app writes it.
const FULL: &str = r#"{
  "method": "telex_advanced",
  "toneStyle": "modern",
  "enabled": false,
  "smartRestore": false,
  "eagerRestore": false,
  "spellCheck": true,
  "autoCapitalize": true,
  "extraOnsets": "zj",
  "toggleHotkey": "alt_shift",
  "toggleCombo": { "vk": 86, "ctrl": true, "alt": false, "shift": true, "win": false, "label": "V" },
  "flipHotkey": "ctrl_shift_z",
  "flipCombo": { "vk": 88, "ctrl": true, "alt": true, "shift": false, "win": false, "label": "X" },
  "launchAtLogin": true,
  "hasCompletedOnboarding": true,
  "appLanguageMemory": { "code.exe": false, "notepad.exe": true },
  "shortcuts": [{ "trigger": "vn", "expansion": "Việt Nam" }]
}"#;

#[test]
fn reads_every_field_of_a_full_file() {
    let s: Settings = serde_json::from_str(FULL).expect("full settings.json must decode");

    assert_eq!(s.method, Method::TelexAdvanced);
    assert_eq!(s.tone_style, ToneStyle::Modern);
    assert!(!s.enabled);
    assert!(!s.smart_restore);
    assert!(!s.eager_restore);
    assert!(s.spell_check);
    assert!(s.auto_capitalize);
    assert_eq!(s.extra_onsets, ExtraOnsetLetters::from_id("zj"));
    assert_eq!(s.toggle_hotkey, Hotkey::AltShift);
    assert_eq!(s.toggle_combo.as_ref().map(|c| c.vk), Some(86));
    assert_eq!(s.flip_hotkey, FlipHotkey::CtrlShiftZ);
    assert_eq!(s.flip_combo.as_ref().map(|c| c.label.as_str()), Some("X"));
    assert!(s.launch_at_login);
    assert!(s.has_completed_onboarding);
    assert_eq!(s.app_language_memory.get("code.exe"), Some(&false));
    assert_eq!(s.app_language_memory.get("notepad.exe"), Some(&true));
    assert_eq!(s.shortcuts[0].expansion, "Việt Nam");
}

#[test]
fn round_trips_through_json_unchanged() {
    let before: Settings = serde_json::from_str(FULL).unwrap();
    let json = serde_json::to_string(&before).unwrap();
    let after: Settings = serde_json::from_str(&json).unwrap();
    assert_eq!(before, after);
}

/// The camelCase keys are the contract — a file written by an older build must
/// keep loading, so the names are asserted literally rather than via round-trip.
#[test]
fn serializes_with_the_documented_key_names() {
    let json = serde_json::to_string(&Settings::default()).unwrap();
    for key in [
        "\"method\"",
        "\"toneStyle\"",
        "\"enabled\"",
        "\"smartRestore\"",
        "\"eagerRestore\"",
        "\"spellCheck\"",
        "\"autoCapitalize\"",
        "\"extraOnsets\"",
        "\"toggleHotkey\"",
        "\"flipHotkey\"",
        "\"launchAtLogin\"",
        "\"hasCompletedOnboarding\"",
        "\"appLanguageMemory\"",
        "\"shortcuts\"",
    ] {
        assert!(json.contains(key), "missing {key} in {json}");
    }
    // Absent combos are omitted, not written as null (`skip_serializing_if`).
    assert!(!json.contains("toggleCombo"), "{json}");
    assert!(!json.contains("flipCombo"), "{json}");
    // The exclusion list is decode-only now — reading it must not write it back.
    assert!(!json.contains("excludedApps"), "{json}");
}

/// Every optional field carries `#[serde(default)]`, so a file from a build that
/// predates it still loads instead of failing the whole read.
#[test]
fn a_minimal_legacy_file_falls_back_to_defaults() {
    let legacy = r#"{
      "method": "vni",
      "enabled": true,
      "smartRestore": true,
      "eagerRestore": true,
      "toggleHotkey": "ctrl_backtick",
      "launchAtLogin": false,
      "hasCompletedOnboarding": false
    }"#;
    let s: Settings = serde_json::from_str(legacy).expect("legacy settings.json must decode");

    assert_eq!(s.tone_style, ToneStyle::Traditional);
    assert!(!s.spell_check);
    assert!(!s.auto_capitalize);
    assert!(
        s.extra_onsets.is_empty(),
        "a file from before the switch spells natively"
    );
    assert_eq!(s.flip_hotkey, FlipHotkey::Off);
    assert!(s.toggle_combo.is_none());
    assert!(s.app_language_memory.is_empty());
    assert!(s.shortcuts.is_empty());
}

#[test]
fn a_new_install_defaults_to_modern_tone_placement() {
    assert_eq!(Settings::default().tone_style, ToneStyle::Modern);
}

#[test]
fn an_explicit_traditional_tone_style_is_preserved() {
    let traditional = FULL.replace(
        "\"toneStyle\": \"modern\"",
        "\"toneStyle\": \"traditional\"",
    );
    let settings: Settings = serde_json::from_str(&traditional).unwrap();
    assert_eq!(settings.tone_style, ToneStyle::Traditional);
}

/// The gõ tắt switch is the one added field whose absent value must not be `false`:
/// a file written before it existed belongs to someone with a working table, and
/// defaulting off would leave them wondering why their shortcuts died.
#[test]
fn a_file_without_the_shortcut_switch_still_expands() {
    let legacy = r#"{
      "method": "vni",
      "enabled": true,
      "smartRestore": true,
      "eagerRestore": true,
      "toggleHotkey": "ctrl_backtick",
      "launchAtLogin": false,
      "hasCompletedOnboarding": false,
      "shortcuts": [{ "trigger": "vn", "expansion": "Việt Nam" }]
    }"#;
    let s: Settings = serde_json::from_str(legacy).expect("legacy settings.json must decode");

    assert!(s.shortcuts_enabled);
    assert_eq!(s.shortcuts.len(), 1);
}

#[test]
fn the_shortcut_switch_round_trips_when_turned_off() {
    let s = Settings {
        shortcuts_enabled: false,
        ..Settings::default()
    };
    let text = serde_json::to_string(&s).expect("serialize");
    let back: Settings = serde_json::from_str(&text).expect("deserialize");
    assert!(!back.shortcuts_enabled);
}

/// Same rule, same reason: a file written before the smart-case switch existed comes
/// from someone whose triggers already match every capitalization. Defaulting off
/// would change what their table expands to, out of nowhere, on an update.
#[test]
fn a_file_without_the_smart_case_switch_still_matches_any_capitalization() {
    let legacy = r#"{
      "method": "vni",
      "enabled": true,
      "smartRestore": true,
      "eagerRestore": true,
      "toggleHotkey": "ctrl_backtick",
      "launchAtLogin": false,
      "hasCompletedOnboarding": false
    }"#;
    let s: Settings = serde_json::from_str(legacy).expect("legacy settings.json must decode");

    assert!(s.shortcut_smart_case);
}

#[test]
fn the_smart_case_switch_round_trips_when_turned_off() {
    let s = Settings {
        shortcut_smart_case: false,
        ..Settings::default()
    };
    let text = serde_json::to_string(&s).expect("serialize");
    let back: Settings = serde_json::from_str(&text).expect("deserialize");
    assert!(!back.shortcut_smart_case);
}

/// Same rule as the gõ tắt switch: absent means on. Someone who has been fighting
/// Funput inside a Japanese IME upgrades into the fix without going looking for it.
#[test]
fn a_file_without_the_foreign_layout_switch_still_auto_switches() {
    let legacy = r#"{
      "method": "vni",
      "enabled": true,
      "smartRestore": true,
      "eagerRestore": true,
      "toggleHotkey": "ctrl_backtick",
      "launchAtLogin": false,
      "hasCompletedOnboarding": false
    }"#;
    let s: Settings = serde_json::from_str(legacy).expect("legacy settings.json must decode");

    assert!(s.auto_english_on_foreign_layout);
}

#[test]
fn the_foreign_layout_switch_round_trips_when_turned_off() {
    let s = Settings {
        auto_english_on_foreign_layout: false,
        ..Settings::default()
    };
    let text = serde_json::to_string(&s).expect("serialize");
    let back: Settings = serde_json::from_str(&text).expect("deserialize");
    assert!(!back.auto_english_on_foreign_layout);
}

/// Same rule as the two switches above: absent means on. Gõ tắt in English mode is
/// new behaviour, but it is behaviour a table's owner asked for by keeping a table —
/// and the switch is one click away for anyone who disagrees.
#[test]
fn a_file_without_the_english_shortcut_switch_expands_in_english_mode() {
    let legacy = r#"{
      "method": "vni",
      "enabled": true,
      "smartRestore": true,
      "eagerRestore": true,
      "toggleHotkey": "ctrl_backtick",
      "launchAtLogin": false,
      "hasCompletedOnboarding": false
    }"#;
    let s: Settings = serde_json::from_str(legacy).expect("legacy settings.json must decode");

    assert!(s.shortcuts_in_english);
}

#[test]
fn the_english_shortcut_switch_round_trips_when_turned_off() {
    let s = Settings {
        shortcuts_in_english: false,
        ..Settings::default()
    };
    let text = serde_json::to_string(&s).expect("serialize");
    assert!(
        text.contains("\"shortcutsInEnglish\":false"),
        "the on-disk key is camelCase, like every other field"
    );
    let back: Settings = serde_json::from_str(&text).expect("deserialize");
    assert!(!back.shortcuts_in_english);
}

/// Same rule again: absent means on. A file written before the switch existed
/// belongs to someone whose pins have been working — an update must not arrive
/// with the per-app memory silently switched off under them.
#[test]
fn a_file_without_the_per_app_switch_still_remembers_apps() {
    let legacy = r#"{
      "method": "vni",
      "enabled": true,
      "smartRestore": true,
      "eagerRestore": true,
      "toggleHotkey": "ctrl_backtick",
      "launchAtLogin": false,
      "hasCompletedOnboarding": false,
      "appLanguageMemory": { "code.exe": false }
    }"#;
    let s: Settings = serde_json::from_str(legacy).expect("legacy settings.json must decode");

    assert!(s.app_language_memory_enabled);
    assert_eq!(s.app_language_memory.get("code.exe"), Some(&false));
}

/// Turning it off must not take the pins with it: the map is what the user gets
/// back when they turn it on again.
#[test]
fn the_per_app_switch_round_trips_when_turned_off_and_keeps_the_pins() {
    let s = Settings {
        app_language_memory_enabled: false,
        app_language_memory: BTreeMap::from([("code.exe".to_string(), false)]),
        ..Settings::default()
    };
    let text = serde_json::to_string(&s).expect("serialize");
    assert!(
        text.contains("\"appLanguageMemoryEnabled\":false"),
        "the on-disk key is camelCase, like every other field"
    );
    let back: Settings = serde_json::from_str(&text).expect("deserialize");
    assert!(!back.app_language_memory_enabled);
    assert_eq!(back.app_language_memory.get("code.exe"), Some(&false));
}

/// Enter and Tab expanding gõ tắt is new behaviour nobody asked for by keeping a
/// table: absent means off, unlike the switches above.
#[test]
fn a_file_without_the_enter_and_tab_switches_leaves_them_off() {
    let legacy = r#"{
      "method": "vni",
      "enabled": true,
      "smartRestore": true,
      "eagerRestore": true,
      "toggleHotkey": "ctrl_backtick",
      "launchAtLogin": false,
      "hasCompletedOnboarding": false
    }"#;
    let s: Settings = serde_json::from_str(legacy).expect("legacy settings.json must decode");

    assert!(!s.shortcut_on_enter);
    assert!(!s.shortcut_on_tab);
}

/// A lone Ctrl tap did nothing before the switch existed, so turning it on takes
/// nothing away from a file that predates it.
#[test]
fn a_file_without_the_ctrl_seal_switch_reads_it_as_on() {
    let legacy = r#"{
      "method": "vni",
      "enabled": true,
      "smartRestore": true,
      "eagerRestore": true,
      "toggleHotkey": "ctrl_backtick",
      "launchAtLogin": false,
      "hasCompletedOnboarding": false
    }"#;
    let s: Settings = serde_json::from_str(legacy).expect("legacy settings.json must decode");

    assert!(s.ctrl_seals_word);
    assert!(Settings::default().ctrl_seals_word);
}

#[test]
fn the_ctrl_seal_switch_round_trips_when_turned_off() {
    let s = Settings {
        ctrl_seals_word: false,
        ..Settings::default()
    };
    let text = serde_json::to_string(&s).expect("serialize");
    assert!(text.contains("\"ctrlSealsWord\":false"));
    let back: Settings = serde_json::from_str(&text).expect("deserialize");
    assert!(!back.ctrl_seals_word);
}

/// Advanced Telex already turned `[` and `]` into vowels. A file from before the
/// switch existed must keep doing that.
#[test]
fn a_file_without_bracket_vowels_keeps_brackets_as_vowels() {
    let legacy = r#"{
      "method": "telex_advanced",
      "enabled": true,
      "smartRestore": true,
      "eagerRestore": true,
      "toggleHotkey": "ctrl_backtick",
      "launchAtLogin": false,
      "hasCompletedOnboarding": false
    }"#;
    let s: Settings = serde_json::from_str(legacy).expect("legacy settings.json must decode");

    assert!(s.bracket_vowels);
}

#[test]
fn the_bracket_vowel_switch_round_trips_when_turned_off() {
    let s = Settings {
        bracket_vowels: false,
        ..Settings::default()
    };
    let text = serde_json::to_string(&s).expect("serialize");
    assert!(text.contains("\"bracketVowels\":false"));
    let back: Settings = serde_json::from_str(&text).expect("deserialize");
    assert!(!back.bracket_vowels);
}

#[test]
fn the_enter_and_tab_switches_round_trip_when_turned_on() {
    let s = Settings {
        shortcut_on_enter: true,
        shortcut_on_tab: true,
        ..Settings::default()
    };
    let text = serde_json::to_string(&s).expect("serialize");
    assert!(text.contains("\"shortcutOnEnter\":true"));
    assert!(text.contains("\"shortcutOnTab\":true"));
    let back: Settings = serde_json::from_str(&text).expect("deserialize");
    assert!(back.shortcut_on_enter && back.shortcut_on_tab);
}
