//! "Tổng quan": the VI/EN and typing method sliders, and the keys under them.
//!
//! To add a key, add an entry to [`KEYS`] and a picture to `ui/kit/keys/icons/`.
//! Its label names the setting; what it does is for the detail to say.

use slint::ComponentHandle;

use super::callbacks;
use crate::shared::packaged::startup_task;
use crate::shared::{commands, shell};
use crate::ui::models::{self, METHODS};
use crate::ui::quick::{Detail, Key, icon};
use crate::{Overview, QuickTint, SettingsWindow};
use funput_config::Settings;

const KEYS: &[Key] = &[
    Key {
        label: "Tự nhớ Anh - Việt",
        detail: Detail::Text("Riêng cho từng app"),
        tint: QuickTint::Warm,
        face: icon!("apps"),
        page: None,
        get: |s| s.app_language_memory_enabled,
        set: commands::set_remember_per_app,
    },
    Key {
        label: "Tự tắt tiếng Việt",
        detail: Detail::Text("Khi gõ Nhật, Hàn…"),
        tint: QuickTint::Violet,
        face: icon!("globe"),
        page: None,
        get: |s| s.auto_english_on_foreign_layout,
        set: commands::set_auto_english_layout,
    },
    Key {
        label: "Gõ tắt",
        detail: Detail::Live(shortcut_count),
        tint: QuickTint::Violet,
        face: icon!("shortcuts"),
        page: Some("shortcuts"),
        get: |s| s.shortcuts_enabled,
        set: commands::set_shortcuts_enabled,
    },
    Key {
        label: "Tự khởi động",
        detail: Detail::Text("Mỗi khi bật máy"),
        tint: QuickTint::Cool,
        face: icon!("power"),
        page: None,
        get: |s| s.launch_at_login,
        set: |on| {
            commands::set_launch_at_login(on);
        },
    },
];

fn shortcut_count(settings: &Settings) -> String {
    match settings.shortcuts.len() {
        0 => "Chưa có mục nào".into(),
        count => format!("Đang có {count} mục"),
    }
}

/// Show the page as the settings stand now, all but the typing method, which
/// [`callbacks::show_method`] shows here and on "Cách gõ" together.
pub(super) fn show(window: &SettingsWindow) {
    let page = window.global::<Overview>();
    page.set_methods(models::methods());
    page.set_keys(Key::show(KEYS));
    show_vi_en(window, shell::enabled());
}

pub(super) fn show_vi_en(window: &SettingsWindow, on: bool) {
    window.global::<Overview>().set_vietnamese(on);
}

pub(super) fn wire(window: &SettingsWindow) {
    let page = window.global::<Overview>();

    let weak = window.as_weak();
    page.on_set_vietnamese(move |on| {
        commands::set_enabled(on);
        if let Some(window) = weak.upgrade() {
            show_vi_en(&window, on);
        }
    });

    let weak = window.as_weak();
    page.on_pick_method(move |index| {
        if let (Some(window), Some(method)) = (weak.upgrade(), METHODS.get(index as usize)) {
            commands::set_method(*method);
            callbacks::show_method(&window, *method);
        }
    });

    let weak = window.as_weak();
    page.on_press_key(move |index| {
        if let Some(window) = weak.upgrade() {
            press(&window, index as usize);
        }
    });

    let weak = window.as_weak();
    page.on_open_page(move |index| {
        let tab = KEYS.get(index as usize).and_then(|key| key.page);
        if let (Some(window), Some(tab)) = (weak.upgrade(), tab) {
            window.set_active(tab.into());
        }
    });
}

fn press(window: &SettingsWindow, index: usize) {
    let rows = window.global::<Overview>().get_keys();
    if Key::press(KEYS, &rows, index) {
        // "Gõ tắt" has the same switch on its own page.
        window.set_shortcuts_enabled(shell::snapshot().shortcuts_enabled);
        return;
    }
    // A Store build's startup task can be held off (or on) by the user or an
    // organization, the only setting here that can refuse. Say where to change it.
    let wanted = !shell::snapshot().launch_at_login;
    let (title, body) = startup_task::refusal(wanted);
    callbacks::notice(window, title, body, false);
}

#[cfg(test)]
mod tests {
    use super::*;
    use funput_config::Shortcut;

    #[test]
    fn every_face_draws() {
        for key in KEYS {
            assert!(key.face.draws(), "{}", key.label);
        }
    }

    /// In the smallest window a longer one wraps, or is cut short.
    #[test]
    fn every_line_fits_its_key() {
        for key in KEYS {
            assert!(key.label.chars().count() <= 18, "{}", key.label);
            if let Detail::Text(text) = key.detail {
                assert!(text.chars().count() <= 20, "{text}");
            }
        }
    }

    #[test]
    fn every_page_is_a_tab() {
        let dock = include_str!("../../../ui/shell/dock.slint");
        for tab in KEYS.iter().filter_map(|key| key.page) {
            assert!(dock.contains(&format!("id: \"{tab}\"")), "{tab}");
        }
    }

    #[test]
    fn the_shortcuts_key_counts_them() {
        let mut settings = Settings::default();
        settings.shortcuts.clear();
        assert_eq!(shortcut_count(&settings), "Chưa có mục nào");
        settings.shortcuts.push(Shortcut {
            trigger: "vn".into(),
            expansion: "Việt Nam".into(),
        });
        assert_eq!(shortcut_count(&settings), "Đang có 1 mục");
    }
}
