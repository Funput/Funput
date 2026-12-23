//! The quick settings that are on or off.

use super::face::{Face, icon};
use crate::QuickTint;
use crate::shared::commands;
use crate::ui::control_center::EXIT_SHORTCUTS;
use funput_config::Settings;

pub(super) struct Key {
    /// The name the setting has in Settings. It may take two lines; a no-break space
    /// keeps the last word from ending up alone on the second.
    pub label: &'static str,
    pub tint: QuickTint,
    pub face: Face,
    /// The exit code that opens this setting's own page in Settings.
    pub page: Option<u8>,
    pub get: fn(&Settings) -> bool,
    pub set: fn(bool),
}

pub(super) const KEYS: &[Key] = &[
    Key {
        label: "Tự động viết\u{a0}hoa",
        tint: QuickTint::Warm,
        face: icon!("capitalize"),
        page: None,
        get: |s| s.auto_capitalize,
        set: commands::set_auto_capitalize,
    },
    Key {
        label: "Kiểm tra chính\u{a0}tả",
        tint: QuickTint::Violet,
        face: icon!("spelling"),
        page: None,
        get: |s| s.spell_check,
        set: commands::set_spell_check,
    },
    Key {
        label: "Tự khôi phục tiếng\u{a0}Anh",
        tint: QuickTint::Cool,
        face: icon!("restore"),
        page: None,
        get: |s| s.smart_restore,
        set: commands::set_smart_restore,
    },
    Key {
        label: "Gõ tắt",
        tint: QuickTint::Warm,
        face: icon!("shortcuts"),
        page: Some(EXIT_SHORTCUTS),
        get: |s| s.shortcuts_enabled,
        set: commands::set_shortcuts_enabled,
    },
];
