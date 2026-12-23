//! The quick settings that are on or off.

use slint::{Model, ModelRc};

use super::face::Face;
use super::model;
use crate::shared::shell;
use crate::{QuickKey, QuickTint};
use funput_config::Settings;

pub(in crate::ui) struct Key {
    /// The name the setting has in Settings. It may take two lines; a no-break space
    /// keeps the last word from ending up alone on the second.
    pub label: &'static str,
    /// A second line that says how things stand. The name then has only the first.
    pub detail: Option<fn(&Settings) -> String>,
    pub tint: QuickTint,
    pub face: Face,
    /// The Settings tab this setting has to itself.
    pub page: Option<&'static str>,
    pub get: fn(&Settings) -> bool,
    pub set: fn(bool),
}

impl Key {
    /// Every key of `table` as the settings stand now.
    pub fn show(table: &[Self]) -> ModelRc<QuickKey> {
        let settings = shell::snapshot();
        model(table.iter().map(|key| QuickKey {
            label: key.label.into(),
            detail: key.detail(&settings).into(),
            tint: key.tint,
            face: key.face.show(),
            on: (key.get)(&settings),
            page: key.page.is_some(),
        }))
    }

    /// Flip the setting behind key `index` of `table`, and show what it now is in
    /// `rows`. Returns whether it changed: some settings are not only ours to change.
    pub fn press(table: &[Self], rows: &ModelRc<QuickKey>, index: usize) -> bool {
        let (Some(key), Some(mut row)) = (table.get(index), rows.row_data(index)) else {
            return false;
        };
        let before = (key.get)(&shell::snapshot());
        (key.set)(!before);
        row.on = (key.get)(&shell::snapshot());
        let changed = row.on != before;
        rows.set_row_data(index, row);
        changed
    }

    fn detail(&self, settings: &Settings) -> String {
        self.detail.map(|say| say(settings)).unwrap_or_default()
    }
}
