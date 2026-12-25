//! "Anh - Việt": what becomes of English words, and the shortcuts between the two.

mod hotkeys;
mod samples;

use std::cell::RefCell;
use std::thread::LocalKey;

use slint::ComponentHandle;

use crate::shared::commands;
use crate::{English, HotkeyKind, SettingsWindow};
use funput_config::{EnglishLevel, FlipHotkey, Hotkey, Settings};

use hotkeys::{HotkeyState, Preset};

thread_local! {
    static TOGGLE: RefCell<HotkeyState<Hotkey>> = const { RefCell::new(HotkeyState::new(Hotkey::CtrlBacktick)) };
    static FLIP: RefCell<HotkeyState<FlipHotkey>> = const { RefCell::new(HotkeyState::new(FlipHotkey::CtrlShiftZ)) };
}

pub(super) fn wire(window: &SettingsWindow) {
    let page = window.global::<English>();
    page.set_telex(samples::TELEX.show());
    page.set_telex_plus(samples::TELEX_PLUS.show());
    page.set_vni(samples::VNI.show());

    on!(English::on_set_level, show, |window, level| {
        if let Some(level) = EnglishLevel::ALL.get(level as usize) {
            commands::set_english_level(*level);
        }
    });
    on!(English::on_set_ctrl_keeps_word, show, |window, on| {
        commands::set_ctrl_seals_word(on);
    });
    on!(English::on_set_flip, show, |window, on| match on {
        true => FLIP.with_borrow(|flip| flip.current().clone()).store(),
        false => commands::set_flip_hotkey(FlipHotkey::Off),
    });
    on!(
        English::on_pick_hotkey,
        show,
        |window, kind, index| match kind {
            HotkeyKind::Toggle => pick(&TOGGLE, index),
            HotkeyKind::Flip => pick(&FLIP, index),
        }
    );
    on!(
        English::on_record_hotkey,
        show,
        |window, kind, press| match kind {
            HotkeyKind::Toggle => hotkeys::record::<Hotkey>(&press),
            HotkeyKind::Flip => hotkeys::record::<FlipHotkey>(&press),
        }
    );
}

fn pick<P: Preset>(hotkey: &'static LocalKey<RefCell<HotkeyState<P>>>, index: i32) {
    if let Some(choice) = hotkey.with_borrow(|hotkey| hotkey.option(index as usize)) {
        choice.store();
    }
}

/// Only reads: three settings make up the level, and some of their combinations are not
/// one this page would write. They stay as they are until a level is picked.
pub(in crate::ui::settings) fn show(window: &SettingsWindow, settings: &Settings) {
    let page = window.global::<English>();
    page.set_level(level(settings));
    page.set_spell_check(settings.spell_check);
    page.set_ctrl_keeps_word(settings.ctrl_seals_word);
    page.set_toggle(TOGGLE.with_borrow_mut(|toggle| toggle.show(settings)));
    page.set_flip(FLIP.with_borrow_mut(|flip| flip.show(settings)));
}

/// The place of the level in [`EnglishLevel::ALL`], as Slint counts.
fn level(settings: &Settings) -> i32 {
    let now = EnglishLevel::of(settings);
    EnglishLevel::ALL
        .iter()
        .position(|level| *level == now)
        .unwrap_or(0) as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use funput_desktop::ShellState;

    #[test]
    fn picking_a_level_changes_the_three_settings_and_nothing_else() {
        let mut before = Settings {
            auto_capitalize: true,
            ctrl_seals_word: false,
            flip_hotkey: FlipHotkey::CtrlShiftX,
            ..Settings::default()
        };
        before.app_language_memory.insert("code.exe".into(), false);
        for (index, picked) in EnglishLevel::ALL.into_iter().enumerate() {
            let mut state = ShellState::new(None);
            state.replace_settings(before.clone());
            state.set_english_level(picked);
            let after = state.settings();
            assert_eq!(level(after), index as i32);
            let expected = Settings {
                spell_check: after.spell_check,
                smart_restore: after.smart_restore,
                eager_restore: after.eager_restore,
                ..before.clone()
            };
            assert_eq!(*after, expected);
        }
    }

    /// A combination of the three that no level writes, and shortcuts older versions
    /// could leave behind, are in the file for good reason until the user picks.
    #[test]
    fn showing_the_page_writes_nothing() {
        let directory = std::env::temp_dir().join(format!("funput-english-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let file = directory.join("settings.json");
        let settings = Settings {
            spell_check: true,
            flip_hotkey: FlipHotkey::Off,
            ..Settings::default()
        };
        settings.save_to(&file);
        let bytes = std::fs::read(&file).unwrap();
        let state = ShellState::new(Some(file.clone()));

        assert_eq!(level(state.settings()), 3);
        HotkeyState::new(Hotkey::CtrlBacktick).show(state.settings());
        HotkeyState::new(FlipHotkey::CtrlShiftZ).show(state.settings());

        assert_eq!(*state.settings(), settings);
        assert_eq!(std::fs::read(&file).unwrap(), bytes);
        std::fs::remove_dir_all(directory).unwrap();
    }
}
