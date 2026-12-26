//! The lists the window shows: what can be done to the letters, and the files.

use funput_convert::{View, casing};

use crate::{CaseChoice, FileLine};

/// The transforms, each with its place among those that are on.
pub(super) fn cases(pressed: &[usize]) -> Vec<CaseChoice> {
    let order = |index| pressed.iter().position(|&on| on == index);
    (0..casing::ALL.len())
        .map(|index| CaseChoice {
            name: casing::name(casing::at(index)).into(),
            order: order(index).map_or(0, |place| place as i32 + 1),
        })
        .collect()
}

pub(super) fn files(view: &View) -> Vec<FileLine> {
    let names = funput_convert::charset_names();
    let named = |charset: usize| names.get(charset).copied().unwrap_or_default();
    view.rows
        .iter()
        .map(|row| FileLine {
            name: (&row.name).into(),
            snippet: (&row.snippet).into(),
            charset: row.charset.map(named).unwrap_or_default().into(),
            note: (&row.note).into(),
            known: row.charset.is_some(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_transform_says_which_it_is_in_the_order_pressed() {
        let orders: Vec<i32> = cases(&[4, 1]).iter().map(|case| case.order).collect();
        assert_eq!(orders, [0, 2, 0, 0, 1]);
    }
}
