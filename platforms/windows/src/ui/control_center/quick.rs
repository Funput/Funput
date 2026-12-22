//! The flyout's quick settings: how the keys of [`keys`] are laid out, shown and
//! pressed.

mod keys;

use slint::{Model, ModelRc, VecModel};

use crate::QuickKey;
use crate::shared::shell;

use keys::KEYS;

/// The most keys a row takes before their labels stop fitting.
const PER_ROW: usize = 4;

/// Rows the grid needs.
pub(super) fn rows() -> usize {
    KEYS.len().div_ceil(PER_ROW)
}

/// Every key as the settings stand now.
pub(super) fn model() -> ModelRc<QuickKey> {
    let settings = shell::snapshot();
    let keys = KEYS.iter().zip(places(KEYS.len()));
    let keys = keys.map(|(quick, (row, column, columns))| {
        let on = (quick.get)(&settings);
        QuickKey {
            label: quick.label.into(),
            tint: quick.tint,
            on,
            icon: quick.face.image(),
            value: quick.face.form(on).into(),
            page: quick.page.is_some(),
            row: row as i32,
            column: column as i32,
            columns: columns as i32,
        }
    });
    ModelRc::new(VecModel::from_iter(keys))
}

/// Flip the setting behind key `index`.
pub(super) fn press(index: usize) {
    if let Some(quick) = KEYS.get(index) {
        (quick.set)(!(quick.get)(&shell::snapshot()));
    }
}

/// Show what the settings now say about key `index`.
pub(super) fn refresh(keys: &ModelRc<QuickKey>, index: usize) {
    if let (Some(quick), Some(mut key)) = (KEYS.get(index), keys.row_data(index)) {
        key.on = (quick.get)(&shell::snapshot());
        key.value = quick.face.form(key.on).into();
        keys.set_row_data(index, key);
    }
}

/// The exit code that opens key `index`'s own page.
pub(super) fn page(index: usize) -> Option<u8> {
    KEYS.get(index)?.page
}

/// `(row, column, columns in that row)` of each of `count` keys: rows as even as
/// they come, the longer ones first.
fn places(count: usize) -> impl Iterator<Item = (usize, usize, usize)> {
    let rows = count.div_ceil(PER_ROW).max(1);
    (0..rows).flat_map(move |row| {
        let columns = count / rows + usize::from(row < count % rows);
        (0..columns).map(move |column| (row, column, columns))
    })
}

#[cfg(test)]
mod tests {
    use slint::Image;

    use super::keys::Face;
    use super::*;
    use crate::ui::control_center::EXIT_SHORTCUTS;

    fn per_row(count: usize) -> Vec<usize> {
        let first = places(count).filter(|(_, column, _)| *column == 0);
        first.map(|(_, _, columns)| columns).collect()
    }

    #[test]
    fn rows_share_the_keys_evenly() {
        assert_eq!(per_row(3), [3]);
        assert_eq!(per_row(4), [4]);
        assert_eq!(per_row(5), [3, 2]);
        assert_eq!(per_row(7), [4, 3]);
        assert_eq!(per_row(8), [4, 4]);
        assert_eq!(per_row(9), [3, 3, 3]);
    }

    #[test]
    fn every_key_has_a_place() {
        for count in 0..=12 {
            assert_eq!(places(count).count(), count);
        }
    }

    #[test]
    fn every_icon_loads() {
        for quick in KEYS {
            if let Face::Icon(svg) = quick.face {
                assert!(Image::load_from_svg_data(svg).is_ok(), "{}", quick.label);
            }
        }
    }

    /// The issue behind the key (#822) asked for the way in as well as the switch.
    #[test]
    fn the_shortcuts_key_opens_its_tab() {
        let index = KEYS.iter().position(|quick| quick.label == "Gõ tắt");
        assert_eq!(index.and_then(page), Some(EXIT_SHORTCUTS));
    }
}
