//! The shortcuts Funput comes with, and where the settings keep the one in use.

use super::Choice;
use crate::shared::commands;
use funput_config::{FlipHotkey, Hotkey, KeyCombo, NO_KEY, Settings};

/// A shortcut Funput comes with.
pub(in super::super) trait Preset: Copy + PartialEq + 'static {
    /// In the order the menu shows them.
    const ALL: &'static [Self];
    fn caps(self) -> &'static [&'static str];
    /// The key it is on, as [`KeyCombo::vk`] has it.
    fn vk(self) -> u16;
    /// The one in use, or `None` while it is off. A recorded one is used over a preset.
    fn read(settings: &Settings) -> Option<Choice<Self>>;
    fn store(self);
    fn store_combo(combo: KeyCombo);
}

impl Preset for Hotkey {
    const ALL: &'static [Self] = &[Self::CtrlBacktick, Self::CtrlSpace, Self::AltShift];

    fn caps(self) -> &'static [&'static str] {
        self.caps()
    }
    fn vk(self) -> u16 {
        match self {
            Self::CtrlBacktick => 0xC0,
            Self::CtrlSpace => 0x20,
            Self::AltShift => NO_KEY,
        }
    }
    fn read(settings: &Settings) -> Option<Choice<Self>> {
        let own = settings.toggle_combo.clone().map(Choice::Own);
        own.or(Some(Choice::Preset(settings.toggle_hotkey)))
    }
    fn store(self) {
        commands::set_toggle_hotkey(self);
    }
    fn store_combo(combo: KeyCombo) {
        commands::set_toggle_combo(combo);
    }
}

impl Preset for FlipHotkey {
    const ALL: &'static [Self] = &[Self::CtrlShiftZ, Self::CtrlShiftX];

    fn caps(self) -> &'static [&'static str] {
        self.caps()
    }
    fn vk(self) -> u16 {
        match self {
            Self::Off => NO_KEY,
            Self::CtrlShiftZ => 0x5A,
            Self::CtrlShiftX => 0x58,
        }
    }
    fn read(settings: &Settings) -> Option<Choice<Self>> {
        let own = settings.flip_combo.clone().map(Choice::Own);
        let preset = Some(settings.flip_hotkey).filter(|preset| *preset != Self::Off);
        own.or(preset.map(Choice::Preset))
    }
    fn store(self) {
        commands::set_flip_hotkey(self);
    }
    fn store_combo(combo: KeyCombo) {
        commands::set_flip_combo(combo);
    }
}
