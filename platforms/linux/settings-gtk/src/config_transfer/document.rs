use serde::{Deserialize, Serialize};

pub(super) const SCHEMA_ID: &str = "app.funput.config";
pub(super) const CURRENT_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ConfigDocument {
    pub schema: String,
    #[serde(default)]
    pub version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exported_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preferences: Option<Preferences>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortcuts: Option<Vec<PortableShortcut>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platform: Option<Platform>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Source {
    pub platform: String,
    pub app_version: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Preferences {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_method: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tone_style: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smart_english_restore: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eager_restore: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spell_check: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_capitalize: Option<bool>,
    /// Letters admitted as extra initial consonants, spelled out (`"zj"`; `""` =
    /// none). Absent leaves the local choice alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra_onsets: Option<String>,
    /// Telex nâng cao's `[` → ơ and `]` → ư. Absent leaves the local choice alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bracket_vowels: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortcuts_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortcut_smart_case: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortcuts_in_english: Option<bool>,
    /// Whether Enter, then Tab, also expand gõ tắt. Portable, like the switches above.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortcut_on_enter: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortcut_on_tab: Option<bool>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct PortableShortcut {
    pub trigger: String,
    pub expansion: String,
}

#[derive(Serialize, Deserialize)]
pub(super) struct Platform {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub linux: Option<LinuxBlock>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct LinuxBlock {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toggle_hotkey: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flip_hotkey: Option<String>,
}

#[derive(Default)]
pub struct ImportSummary {
    pub shortcuts_added: usize,
    pub shortcuts_updated: usize,
    pub applied_platform: bool,
    /// Set on import; the Settings toast does not surface it.
    #[allow(dead_code)]
    pub newer_version: bool,
}
