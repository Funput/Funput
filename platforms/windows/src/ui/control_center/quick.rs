//! The flyout's quick settings, shown and changed.
//!
//! To add one, add an entry to a table: [`keys`] for a setting that is on or off,
//! [`choices`] for one that picks between two. A picture goes in
//! `ui/control_center/keys/`. Layout, look and callbacks all follow from the entry.

mod choices;
mod face;
mod keys;

use slint::{Model, ModelRc, VecModel};

use crate::shared::shell;
use crate::{QuickChoice, QuickKey, QuickOption};

use choices::CHOICES;
use keys::KEYS;

/// Every key as the settings stand now.
pub(super) fn keys() -> ModelRc<QuickKey> {
    let settings = shell::snapshot();
    model(KEYS.iter().map(|key| QuickKey {
        label: key.label.into(),
        tint: key.tint,
        face: key.face.show(),
        on: (key.get)(&settings),
        page: key.page.is_some(),
    }))
}

/// Every choice as the settings stand now.
pub(super) fn choices() -> ModelRc<QuickChoice> {
    let settings = shell::snapshot();
    model(CHOICES.iter().map(|choice| QuickChoice {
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

/// Flip the setting behind key `index`, and show what it now is.
pub(super) fn press(keys: &ModelRc<QuickKey>, index: usize) {
    if let (Some(key), Some(mut row)) = (KEYS.get(index), keys.row_data(index)) {
        (key.set)(!(key.get)(&shell::snapshot()));
        row.on = (key.get)(&shell::snapshot());
        keys.set_row_data(index, row);
    }
}

/// Pick `option` of choice `index`, and show what the setting now is.
pub(super) fn pick(choices: &ModelRc<QuickChoice>, index: usize, option: usize) {
    if let (Some(choice), Some(mut row)) = (CHOICES.get(index), choices.row_data(index)) {
        if let Some(option) = choice.options.get(option) {
            (option.pick)();
        }
        row.current = choice.current(&shell::snapshot()) as i32;
        choices.set_row_data(index, row);
    }
}

/// The Settings tab key `index` opens.
pub(super) fn page(index: usize) -> Option<&'static str> {
    KEYS.get(index)?.page
}

fn model<T: Clone + 'static>(rows: impl Iterator<Item = T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from_iter(rows))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::control_center::exit;
    use funput_config::Settings;

    #[test]
    fn every_face_draws() {
        let options = CHOICES.iter().flat_map(|choice| choice.options);
        let faces = KEYS.iter().map(|key| (key.label, &key.face));
        for (name, face) in faces.chain(options.map(|option| (option.name, &option.face))) {
            assert!(face.draws(), "{name}");
        }
    }

    /// A third option would leave its slider no room for the names.
    #[test]
    fn a_choice_is_between_two() {
        for choice in CHOICES {
            assert_eq!(choice.options.len(), 2, "{}", choice.label);
        }
    }

    #[test]
    fn one_option_of_a_choice_is_current() {
        for choice in CHOICES {
            let current = choice
                .options
                .iter()
                .filter(|o| (o.is_current)(&Settings::default()));
            assert_eq!(current.count(), 1, "{}", choice.label);
        }
    }

    #[test]
    fn every_page_can_be_opened() {
        for tab in KEYS.iter().filter_map(|key| key.page) {
            assert!(
                exit::code_for(tab).is_some(),
                "{tab} is missing from exit::TABS"
            );
        }
    }

    /// The issue behind the key (#822) asked for the way in as well as the switch.
    #[test]
    fn the_shortcuts_key_opens_its_tab() {
        let index = KEYS.iter().position(|key| key.label == "Gõ tắt");
        assert_eq!(index.and_then(page), Some("shortcuts"));
    }
}
