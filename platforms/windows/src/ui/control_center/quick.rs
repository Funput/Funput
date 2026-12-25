//! The flyout's quick settings.
//!
//! To add one, add an entry to a table: [`KEYS`] for a setting that is on or off,
//! [`CHOICES`] for one that picks between two. A picture goes in
//! `ui/kit/keys/icons/`. Layout, look and callbacks all follow from the entry.

use crate::shared::commands;
use crate::ui::quick::{Choice, Choosable, Detail, Face, Key, icon};
use crate::{Page, QuickTint};
use funput_config::ToneStyle;

pub(super) const KEYS: &[Key] = &[
    Key {
        label: "Tự động viết\u{a0}hoa",
        detail: Detail::None,
        tint: QuickTint::Warm,
        face: icon!("capitalize"),
        page: None,
        get: |s| s.auto_capitalize,
        set: commands::set_auto_capitalize,
    },
    Key {
        label: "Kiểm tra chính\u{a0}tả",
        detail: Detail::None,
        tint: QuickTint::Violet,
        face: icon!("spelling"),
        page: None,
        get: |s| s.spell_check,
        set: commands::set_spell_check,
    },
    Key {
        label: "Tự khôi phục tiếng\u{a0}Anh",
        detail: Detail::None,
        tint: QuickTint::Cool,
        face: icon!("restore"),
        page: None,
        get: |s| s.smart_restore,
        set: commands::set_smart_restore,
    },
    Key {
        label: "Gõ tắt",
        detail: Detail::None,
        tint: QuickTint::Warm,
        face: icon!("shortcuts"),
        page: Some(Page::Shortcuts),
        get: |s| s.shortcuts_enabled,
        set: commands::set_shortcuts_enabled,
    },
];

pub(super) const CHOICES: &[Choice] = &[Choice {
    label: "Kiểu đặt dấu",
    tint: QuickTint::Violet,
    options: &[
        Choosable {
            name: "Truyền thống",
            detail: "hòa, khỏe",
            face: Face::Glyph("òa"),
            is_current: |s| s.tone_style == ToneStyle::Traditional,
            pick: || commands::set_tone_style(ToneStyle::Traditional),
        },
        Choosable {
            name: "Hiện đại",
            detail: "hoà, khoẻ",
            face: Face::Glyph("oà"),
            is_current: |s| s.tone_style == ToneStyle::Modern,
            pick: || commands::set_tone_style(ToneStyle::Modern),
        },
    ],
}];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::control_center::exit;
    use funput_config::Settings;

    #[test]
    fn every_face_draws() {
        let options = CHOICES.iter().flat_map(|choice| choice.options);
        let faces = KEYS.iter().map(|key| (key.label, &key.face));
        for (name, face) in faces.chain(options.map(|option| (option.name, &option.face))) {
            assert!(face.draws(), "{name}");
        }
    }

    /// A third option would leave its slider no room for the names.
    #[test]
    fn a_choice_is_between_two() {
        for choice in CHOICES {
            assert_eq!(choice.options.len(), 2, "{}", choice.label);
        }
    }

    #[test]
    fn one_option_of_a_choice_is_current() {
        for choice in CHOICES {
            let current = choice
                .options
                .iter()
                .filter(|o| (o.is_current)(&Settings::default()));
            assert_eq!(current.count(), 1, "{}", choice.label);
        }
    }

    #[test]
    fn every_page_can_be_opened() {
        for page in KEYS.iter().filter_map(|key| key.page) {
            assert!(
                exit::code_for(page).is_some(),
                "{page:?} is missing from exit::PAGES"
            );
        }
    }

    /// The issue behind the key (#822) asked for the way in as well as the switch.
    #[test]
    fn the_shortcuts_key_opens_its_page() {
        let key = KEYS.iter().find(|key| key.label == "Gõ tắt");
        assert_eq!(key.and_then(|key| key.page), Some(Page::Shortcuts));
    }
}
