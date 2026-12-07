use serde::{Deserialize, Deserializer, Serialize};

use super::{ExtraOnsetLetters, FlipHotkey, Hotkey, Method, Shortcut, ToneStyle};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub method: Method,
    #[serde(default = "legacy_tone_style_default")]
    pub tone_style: ToneStyle,
    pub enabled: bool,
    pub smart_restore: bool,
    pub eager_restore: bool,
    #[serde(default)]
    pub spell_check: bool,
    #[serde(default)]
    pub auto_capitalize: bool,
    /// "Phụ âm đầu mở rộng": letters admitted as initial consonants beyond Vietnamese
    /// spelling (`zô`, `fải`, `wá`, `jờ`). **None** by default, including for a file
    /// written before the key existed — admitting one also lets English with a
    /// Vietnamese rhyme compose (`fast` → `fát`). Stored spelled out (`"zj"`).
    #[serde(default, deserialize_with = "lenient_onsets")]
    pub extra_onsets: ExtraOnsetLetters,
    /// Telex nâng cao types `[` as ơ and `]` as ư; off, both stay punctuation and `w`
    /// still makes ư. Defaults to **on**, including for a file written before the key
    /// existed: that is how Telex nâng cao has always typed.
    #[serde(default = "on")]
    pub bracket_vowels: bool,
    pub toggle_hotkey: Hotkey,
    #[serde(default)]
    pub flip_hotkey: FlipHotkey,
    /// Hidden from Settings UI; kept so wholesale `save()` does not drop the key.
    pub launch_at_login: bool,
    pub has_completed_onboarding: bool,
    #[serde(default)]
    pub shortcuts: Vec<Shortcut>,
    /// Whether the table above expands at all. The rows stay stored either way.
    #[serde(default = "on")]
    pub shortcuts_enabled: bool,
    /// Whether a trigger matches however it was capitalized, with the expansion
    /// re-cased to match. Defaults to **on**, including for a file written before
    /// the key existed — same rule as `shortcuts_enabled`.
    #[serde(default = "on")]
    pub shortcut_smart_case: bool,
    /// Whether the table also expands while Vietnamese is off.
    #[serde(default = "on")]
    pub shortcuts_in_english: bool,
    /// Whether Enter, then Tab, also expand a trigger, the key then reaching the app.
    /// **Off** by default and when absent: Enter sends in a chat, Tab accepts a
    /// completion, so an expansion there has to be asked for.
    #[serde(default)]
    pub shortcut_on_enter: bool,
    #[serde(default)]
    pub shortcut_on_tab: bool,
}

fn on() -> bool {
    true
}

/// Anything but a string reads as no letter, as the addon reads it, instead of
/// failing the whole document: `load()` would fall back to defaults and the next
/// save would write them over every key the user has.
fn lenient_onsets<'de, D: Deserializer<'de>>(d: D) -> Result<ExtraOnsetLetters, D::Error> {
    Ok(match serde_json::Value::deserialize(d)? {
        serde_json::Value::String(id) => ExtraOnsetLetters::from_id(&id),
        _ => ExtraOnsetLetters::NONE,
    })
}

fn legacy_tone_style_default() -> ToneStyle {
    ToneStyle::Traditional
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            method: Method::Vni,
            tone_style: ToneStyle::Modern,
            enabled: true,
            smart_restore: true,
            eager_restore: true,
            spell_check: false,
            auto_capitalize: false,
            extra_onsets: ExtraOnsetLetters::NONE,
            bracket_vowels: true,
            toggle_hotkey: Hotkey::CtrlBacktick,
            flip_hotkey: FlipHotkey::Off,
            launch_at_login: false,
            has_completed_onboarding: false,
            shortcuts: Vec::new(),
            shortcuts_enabled: true,
            shortcut_smart_case: true,
            shortcuts_in_english: true,
            shortcut_on_enter: false,
            shortcut_on_tab: false,
        }
    }
}
