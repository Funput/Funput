//! The quick settings that are on or off.

use slint::{Model, ModelRc};

use super::face::Face;
use super::model;
use crate::shared::shell;
use crate::{QuickKey, QuickTint};
use funput_config::Settings;

/// The line under a key's name. With one, the name has a single line to fit on.
pub(in crate::ui) enum Detail {
    None,
    /// What the setting does.
    Text(&'static str),
    /// How things stand.
    Live(fn(&Settings) -> String),
}

pub(in crate::ui) struct Key {
    /// What the setting is called on a key. Settings may show it another way: there the
    /// spelling check and restoring English are steps of one choice. It may take two
    /// lines; a no-break space keeps the last word from ending up alone on the second.
    pub label: &'static str,
    pub detail: Detail,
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
            detail: key.detail.show(&settings).into(),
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
}

impl Detail {
    fn show(&self, settings: &Settings) -> String {
        match self {
            Self::None => String::new(),
            Self::Text(text) => (*text).into(),
            Self::Live(say) => say(settings),
        }
    }
}
