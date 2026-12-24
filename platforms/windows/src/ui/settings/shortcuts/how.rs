//! "Cách bung": the settings that say when a trigger expands.

use slint::{ComponentHandle, ModelRc};

use crate::shared::commands;
use crate::ui::quick::{Detail, Face, Key, icon};
use crate::{QuickKey, QuickTint, SettingsWindow, Shortcuts};

const KEYS: &[Key] = &[
    Key {
        label: "Tự nhận hoa, thường",
        detail: Detail::Text("Ck ra Chuyển khoản"),
        tint: QuickTint::Violet,
        face: icon!("case"),
        page: None,
        get: |s| s.shortcut_smart_case,
        set: commands::set_shortcut_smart_case,
    },
    Key {
        label: "Cả khi gõ tiếng Anh",
        detail: Detail::Text("Vẫn bung khi đang ở EN"),
        tint: QuickTint::Cool,
        face: Face::Glyph("EN"),
        page: None,
        get: |s| s.shortcuts_in_english,
        set: commands::set_shortcuts_in_english,
    },
    Key {
        label: "Bung bằng Enter",
        detail: Detail::Text("Bung xong mới xuống dòng hoặc gửi"),
        tint: QuickTint::Warm,
        face: icon!("enter"),
        page: None,
        get: |s| s.shortcut_on_enter,
        set: commands::set_shortcut_on_enter,
    },
    Key {
        label: "Bung bằng Tab",
        detail: Detail::Text("Bung xong mới sang ô kế tiếp"),
        tint: QuickTint::Warm,
        face: icon!("tab"),
        page: None,
        get: |s| s.shortcut_on_tab,
        set: commands::set_shortcut_on_tab,
    },
];

pub(super) fn show() -> ModelRc<QuickKey> {
    Key::show(KEYS)
}

pub(super) fn press(window: &SettingsWindow, index: usize) {
    let rows = window.global::<Shortcuts>().get_how();
    Key::press(KEYS, &rows, index);
}

#[cfg(test)]
mod tests {
    use super::KEYS;

    #[test]
    fn every_face_draws() {
        for key in KEYS {
            assert!(key.face.draws(), "{}", key.label);
        }
    }
}
