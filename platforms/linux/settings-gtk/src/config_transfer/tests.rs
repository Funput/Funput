use super::*;
use crate::settings::{ExtraOnsetLetters, Hotkey, Method, Shortcut, ToneStyle};

#[test]
fn round_trip_preserves_state() {
    let source = Settings {
        method: Method::TelexAdvanced,
        tone_style: ToneStyle::Modern,
        toggle_hotkey: Hotkey::AltShift,
        shortcuts: vec![Shortcut {
            trigger: "vn".into(),
            expansion: "Việt Nam".into(),
        }],
        shortcuts_enabled: false,
        shortcut_smart_case: false,
        shortcuts_in_english: false,
        shortcut_on_enter: true,
        shortcut_on_tab: true,
        ..Settings::default()
    };
    assert_eq!(
        serde_json::to_value(&source).unwrap()["method"],
        "telex_advanced"
    );
    let json = serde_json::to_string(&to_document(&source)).unwrap();
    let mut imported = Settings::default();
    apply(&mut imported, &serde_json::from_str(&json).unwrap());
    assert_eq!(imported.method, Method::TelexAdvanced);
    assert_eq!(imported.tone_style, ToneStyle::Modern);
    assert_eq!(imported.toggle_hotkey, Hotkey::AltShift);
    assert_eq!(imported.shortcuts.len(), 1);
    assert!(!imported.shortcuts_enabled);
    assert!(!imported.shortcut_smart_case);
    assert!(!imported.shortcuts_in_english);
    assert!(imported.shortcut_on_enter && imported.shortcut_on_tab);
}

#[test]
fn a_document_without_the_gõ_tắt_switches_leaves_them_alone() {
    // The first three default to on, so a file predating them describes a table that
    // expands, smart-cased. Reading their absence as "off" would silently change what
    // an imported table expands to; and absent is never "off" for Enter and Tab either.
    let mut settings = Settings {
        shortcuts_enabled: false,
        shortcut_smart_case: false,
        shortcuts_in_english: false,
        shortcut_on_enter: true,
        shortcut_on_tab: true,
        ..Settings::default()
    };
    let doc = serde_json::from_str(
        r#"{"schema":"app.funput.config","version":1,"preferences":{"inputMethod":"telex"}}"#,
    )
    .unwrap();
    apply(&mut settings, &doc);
    assert_eq!(settings.method, Method::Telex); // the block was read
    assert!(!settings.shortcuts_enabled); // and these survived it
    assert!(!settings.shortcut_smart_case);
    assert!(!settings.shortcuts_in_english);
    assert!(settings.shortcut_on_enter && settings.shortcut_on_tab);
}

#[test]
fn an_older_export_that_carries_non_preedit_still_imports() {
    // Direct typing used to travel in `platform.linux`. The key is ignored now, like any
    // other this build does not know; the rest of the block must still apply, and an
    // export made here must not write it again.
    let mut settings = Settings::default();
    let doc = serde_json::from_str(
        r#"{"schema":"app.funput.config","version":1,"platform":{"linux":{"toggleHotkey":"alt_shift","nonPreedit":false}}}"#,
    )
    .unwrap();
    apply(&mut settings, &doc);
    assert_eq!(settings.toggle_hotkey, Hotkey::AltShift); // the block was read
    let json = serde_json::to_string(&to_document(&settings)).unwrap();
    assert!(!json.contains("nonPreedit"), "{json}");
}

#[test]
fn merges_shortcuts_by_trigger() {
    let mut settings = Settings {
        shortcuts: vec![Shortcut {
            trigger: "vn".into(),
            expansion: "old".into(),
        }],
        ..Settings::default()
    };
    let doc = serde_json::from_str(
        r#"{"schema":"app.funput.config","version":1,"shortcuts":[{"trigger":"vn","expansion":"Việt Nam"},{"trigger":"kg","expansion":"không"}]}"#,
    )
    .unwrap();
    let summary = apply(&mut settings, &doc);
    assert_eq!((summary.shortcuts_added, summary.shortcuts_updated), (1, 1));
    assert_eq!(settings.shortcuts.len(), 2);
}

#[test]
fn imports_other_platforms_without_platform_state() {
    let files = [
        (
            r#"{"schema":"app.funput.config","version":1,"preferences":{"inputMethod":"vni","toneStyle":"modern"},"platform":{"macos":{"excludedApps":[]}}}"#,
            Method::Vni,
        ),
        (
            r#"{"schema":"app.funput.config","version":1,"preferences":{"inputMethod":"telex"},"platform":{"windows":{"toggleHotkey":"ctrl_space"}}}"#,
            Method::Telex,
        ),
    ];
    for (json, method) in files {
        let mut settings = Settings::default();
        let summary = apply(&mut settings, &serde_json::from_str(json).unwrap());
        assert_eq!(settings.method, method);
        assert!(!summary.applied_platform);
    }
}

// --- extra onsets ------------------------------------------------------------

/// The letters travel as `preferences.extraOnsets`, spelled out — the form every
/// platform reads (`crates/funput-config/src/transfer/tests.rs` keeps the same rule).
#[test]
fn extra_onsets_survive_export_and_import() {
    let source = Settings {
        extra_onsets: ExtraOnsetLetters::from_id("jf"),
        ..Settings::default()
    };
    let json = serde_json::to_string(&to_document(&source)).unwrap();
    assert!(json.contains("\"extraOnsets\":\"fj\""), "{json}");
    let mut imported = Settings::default();
    apply(&mut imported, &serde_json::from_str(&json).unwrap());
    assert_eq!(imported.extra_onsets, ExtraOnsetLetters::from_id("fj"));
}

#[test]
fn a_document_without_extra_onsets_keeps_the_local_letters() {
    let mut settings = Settings {
        extra_onsets: ExtraOnsetLetters::from_id("z"),
        ..Settings::default()
    };
    let doc = serde_json::from_str(
        r#"{"schema":"app.funput.config","version":1,"preferences":{"inputMethod":"telex"}}"#,
    )
    .unwrap();
    apply(&mut settings, &doc);
    assert_eq!(settings.method, Method::Telex); // the block was read
    assert_eq!(settings.extra_onsets, ExtraOnsetLetters::from_id("z"));
}

#[test]
fn extra_onsets_import_empty_as_none_and_skip_unknown_letters() {
    let import = |value: &str| {
        let mut settings = Settings {
            extra_onsets: ExtraOnsetLetters::ALL,
            ..Settings::default()
        };
        let json = format!(
            r#"{{"schema":"app.funput.config","version":1,"preferences":{{"extraOnsets":"{value}"}}}}"#
        );
        apply(&mut settings, &serde_json::from_str(&json).unwrap());
        settings.extra_onsets
    };
    assert_eq!(import(""), ExtraOnsetLetters::NONE);
    assert_eq!(import("zxq"), ExtraOnsetLetters::from_id("z"));
    assert_eq!(import("WJ"), ExtraOnsetLetters::from_id("wj"));
}

// --- bracket vowels ----------------------------------------------------------

#[test]
fn bracket_vowels_off_survives_export_and_import() {
    let source = Settings {
        bracket_vowels: false,
        ..Settings::default()
    };
    let json = serde_json::to_string(&to_document(&source)).unwrap();
    assert!(json.contains("\"bracketVowels\":false"), "{json}");
    let mut imported = Settings::default();
    apply(&mut imported, &serde_json::from_str(&json).unwrap());
    assert!(!imported.bracket_vowels);
}

#[test]
fn a_document_without_bracket_vowels_keeps_the_local_choice() {
    let mut settings = Settings {
        bracket_vowels: false,
        ..Settings::default()
    };
    let doc = serde_json::from_str(
        r#"{"schema":"app.funput.config","version":1,"preferences":{"inputMethod":"telex_advanced"}}"#,
    )
    .unwrap();
    apply(&mut settings, &doc);
    assert_eq!(settings.method, Method::TelexAdvanced); // the block was read
    assert!(!settings.bracket_vowels);
}
