//! The table of quick settings.
//!
//! To add one, add an entry to [`KEYS`] and its icon to `ui/control_center/keys/`.
//! The grid, the light and the callbacks all follow from this table.

use slint::Image;

use crate::QuickTint;
use crate::shared::commands;
use crate::ui::control_center::EXIT_SHORTCUTS;
use funput_config::{Settings, ToneStyle};

/// What a key shows beside its label.
pub(super) enum Face {
    /// A picture, lit while the setting is on.
    Icon(&'static [u8]),
    /// The form in use of a setting that has two: the one for off, then for on.
    Forms(&'static str, &'static str),
}

pub(super) struct Quick {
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

macro_rules! icon {
    ($name:literal) => {
        Face::Icon(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/ui/control_center/keys/",
            $name,
            ".svg"
        )))
    };
}

pub(super) const KEYS: &[Quick] = &[
    Quick {
        label: "Tự động viết\u{a0}hoa",
        tint: QuickTint::Warm,
        face: icon!("capitalize"),
        page: None,
        get: |s| s.auto_capitalize,
        set: commands::set_auto_capitalize,
    },
    Quick {
        label: "Kiểm tra chính\u{a0}tả",
        tint: QuickTint::Violet,
        face: icon!("spelling"),
        page: None,
        get: |s| s.spell_check,
        set: commands::set_spell_check,
    },
    Quick {
        label: "Tự khôi phục tiếng\u{a0}Anh",
        tint: QuickTint::Cool,
        face: icon!("restore"),
        page: None,
        get: |s| s.smart_restore,
        set: commands::set_smart_restore,
    },
    Quick {
        label: "Gõ tắt",
        tint: QuickTint::Warm,
        face: icon!("shortcuts"),
        page: Some(EXIT_SHORTCUTS),
        get: |s| s.shortcuts_enabled,
        set: commands::set_shortcuts_enabled,
    },
    Quick {
        label: "Kiểu đặt dấu",
        tint: QuickTint::Violet,
        face: Face::Forms("òa", "oà"),
        page: None,
        get: |s| s.tone_style == ToneStyle::Modern,
        set: |modern| {
            commands::set_tone_style(if modern {
                ToneStyle::Modern
            } else {
                ToneStyle::Traditional
            });
        },
    },
];

impl Face {
    pub fn form(&self, on: bool) -> &'static str {
        match self {
            Self::Icon(_) => "",
            Self::Forms(off, _) if !on => off,
            Self::Forms(_, on) => on,
        }
    }

    pub fn image(&self) -> Image {
        match self {
            Self::Icon(svg) => Image::load_from_svg_data(svg).unwrap_or_default(),
            Self::Forms(..) => Image::default(),
        }
    }
}
