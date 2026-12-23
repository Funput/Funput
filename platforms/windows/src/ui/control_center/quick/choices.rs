//! The quick settings that pick between two, where "on" and "off" would not say what
//! is being picked.

use super::face::Face;
use crate::QuickTint;
use crate::shared::commands;
use funput_config::{Settings, ToneStyle};

pub(super) struct Choice {
    /// The names the setting and its options have in Settings.
    pub label: &'static str,
    pub options: &'static [Choosable],
    pub tint: QuickTint,
    /// Both speak of an option by its place in `options`.
    pub get: fn(&Settings) -> usize,
    pub set: fn(usize),
}

pub(super) struct Choosable {
    pub name: &'static str,
    /// What picking it does, in a few letters: an example rather than a sentence.
    pub detail: &'static str,
    pub face: Face,
}

const TONE_STYLES: [ToneStyle; 2] = [ToneStyle::Traditional, ToneStyle::Modern];

pub(super) const CHOICES: &[Choice] = &[Choice {
    label: "Kiểu đặt dấu",
    options: &[
        Choosable {
            name: "Truyền thống",
            detail: "hòa, khỏe",
            face: Face::Glyph("òa"),
        },
        Choosable {
            name: "Hiện đại",
            detail: "hoà, khoẻ",
            face: Face::Glyph("oà"),
        },
    ],
    tint: QuickTint::Violet,
    get: |s| usize::from(s.tone_style == ToneStyle::Modern),
    set: |option| commands::set_tone_style(TONE_STYLES[option]),
}];
