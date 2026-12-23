//! The quick settings that pick between two, where "on" and "off" would not say what
//! is being picked.

use super::face::Face;
use crate::QuickTint;
use crate::shared::commands;
use funput_config::{Settings, ToneStyle};

pub(super) struct Choice {
    /// The name the setting has in Settings, as `Choosable::name` is its option's.
    pub label: &'static str,
    pub tint: QuickTint,
    pub options: &'static [Choosable],
}

pub(super) struct Choosable {
    pub name: &'static str,
    /// What picking it does, in a few letters: an example rather than a sentence.
    pub detail: &'static str,
    pub face: Face,
    pub is_current: fn(&Settings) -> bool,
    pub pick: fn(),
}

impl Choice {
    /// The place in `options` of the one in use.
    pub fn current(&self, settings: &Settings) -> usize {
        let current = self.options.iter().position(|o| (o.is_current)(settings));
        current.unwrap_or(0)
    }
}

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
