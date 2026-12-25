//! The fixed hotkey presets, the alternative to a user-recorded [`super::KeyCombo`].
//!
//! `caps()` is the keycap list the UI renders; it is shaped like `KeyCombo::caps()`
//! so a settings row can display either source without knowing which it has. `vk()` is
//! the same for `KeyCombo::vk`.

use serde::{Deserialize, Serialize};

use super::NO_KEY;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Hotkey {
    CtrlBacktick,
    CtrlSpace,
    AltShift,
}

impl Hotkey {
    pub fn id(self) -> &'static str {
        match self {
            Self::CtrlBacktick => "ctrl_backtick",
            Self::CtrlSpace => "ctrl_space",
            Self::AltShift => "alt_shift",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "ctrl_backtick" => Some(Self::CtrlBacktick),
            "ctrl_space" => Some(Self::CtrlSpace),
            "alt_shift" => Some(Self::AltShift),
            _ => None,
        }
    }

    pub fn caps(self) -> &'static [&'static str] {
        match self {
            Self::CtrlBacktick => &["Ctrl", "`"],
            Self::CtrlSpace => &["Ctrl", "Space"],
            Self::AltShift => &["Alt", "Shift"],
        }
    }

    /// The Win32 virtual-key of the main key, or [`NO_KEY`] for modifiers alone.
    pub fn vk(self) -> u16 {
        match self {
            Self::CtrlBacktick => 0xC0, // VK_OEM_3
            Self::CtrlSpace => 0x20,
            Self::AltShift => NO_KEY,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlipHotkey {
    #[default]
    Off,
    CtrlShiftZ,
    CtrlShiftX,
}

impl FlipHotkey {
    pub fn id(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::CtrlShiftZ => "ctrl_shift_z",
            Self::CtrlShiftX => "ctrl_shift_x",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "off" => Some(Self::Off),
            "ctrl_shift_z" => Some(Self::CtrlShiftZ),
            "ctrl_shift_x" => Some(Self::CtrlShiftX),
            _ => None,
        }
    }

    pub fn caps(self) -> &'static [&'static str] {
        match self {
            Self::Off => &["—"],
            Self::CtrlShiftZ => &["Ctrl", "Shift", "Z"],
            Self::CtrlShiftX => &["Ctrl", "Shift", "X"],
        }
    }

    /// The Win32 virtual-key of the main key; for a letter, its uppercase ASCII code.
    pub fn vk(self) -> u16 {
        match self {
            Self::Off => NO_KEY,
            Self::CtrlShiftZ => 0x5A,
            Self::CtrlShiftX => 0x58,
        }
    }
}
