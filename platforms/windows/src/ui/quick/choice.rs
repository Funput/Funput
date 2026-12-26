//! The quick settings that pick one of several, where "on" and "off" would not say
//! what is being picked.

use slint::{Model, ModelRc};

use super::face::Face;
use super::model;
use crate::shared::shell;
use crate::{QuickChoice, QuickOption, QuickTint};
use funput_config::Settings;

pub(in crate::ui) struct Choice {
    /// The name the setting has in Settings, as `Choosable::name` is its option's.
    pub label: &'static str,
    pub tint: QuickTint,
    pub options: &'static [Choosable],
}

pub(in crate::ui) struct Choosable {
    pub name: &'static str,
    /// What picking it does, in a few letters: an example rather than a sentence.
    pub detail: &'static str,
    pub face: Face,
    pub is_current: fn(&Settings) -> bool,
    pub pick: fn(),
}

impl Choice {
    /// Every choice of `table` as the settings stand now.
    pub fn show(table: &[Self]) -> ModelRc<QuickChoice> {
        let settings = shell::snapshot();
        model(table.iter().map(|choice| QuickChoice {
            label: choice.label.into(),
            tint: choice.tint,
            options: model(choice.options.iter().map(|option| QuickOption {
                name: option.name.into(),
                detail: option.detail.into(),
                face: option.face.show(),
            })),
            current: choice.current(&settings) as i32,
        }))
    }

    /// Pick `option` of choice `index` of `table`, and show what the setting now is in
    /// `rows`.
    pub fn pick(table: &[Self], rows: &ModelRc<QuickChoice>, index: usize, option: usize) {
        let (Some(choice), Some(mut row)) = (table.get(index), rows.row_data(index)) else {
            return;
        };
        if let Some(option) = choice.options.get(option) {
            (option.pick)();
        }
        row.current = shell::read(|settings| choice.current(settings)) as i32;
        rows.set_row_data(index, row);
    }

    /// The place in `options` of the one in use.
    fn current(&self, settings: &Settings) -> usize {
        let current = self.options.iter().position(|o| (o.is_current)(settings));
        current.unwrap_or(0)
    }
}
