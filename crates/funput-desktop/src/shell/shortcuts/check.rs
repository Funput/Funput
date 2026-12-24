//! What the Gõ tắt page says about each row, and which rows reach the engine.
//!
//! A row is never dropped for what it says: a trigger that can never fire, or one
//! the table already holds, stays saved and on screen with a note, so a table
//! imported or written by an older build loses nothing. It only stays out of the
//! engine.
//!
//! Everything here walks the table once, whatever its size: the hook's process asks on
//! the thread that answers keys, after every edit made in Settings.

use std::collections::{HashMap, HashSet};

use funput_config::Shortcut;
use funput_core::shortcut::{check_trigger, stored_case};

/// The note about one row. An error means the row never expands; a warning only
/// explains how it shares a word with another row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShortcutNote {
    pub error: Option<String>,
    pub warning: Option<String>,
}

impl ShortcutNote {
    fn error(reason: impl Into<String>) -> Self {
        Self {
            error: Some(reason.into()),
            warning: None,
        }
    }

    /// Whether there is anything to tell.
    pub fn is_empty(&self) -> bool {
        self.error.is_none() && self.warning.is_none()
    }
}

/// One note per row of `rows`, in order. A row with no trigger yet gets none.
pub fn shortcut_notes(rows: &[Shortcut]) -> Vec<ShortcutNote> {
    let variants = case_variants(rows);
    let mut seen = HashSet::with_capacity(rows.len());
    rows.iter()
        .map(|row| {
            let trigger = row.trigger.as_str();
            let repeats = !seen.insert(trigger);
            if trigger.is_empty() {
                ShortcutNote::default()
            } else if let Err(error) = check_trigger(trigger) {
                ShortcutNote::error(error.to_string())
            } else if repeats {
                ShortcutNote::error("Chữ tắt này đã có trong bảng, dòng này không bung.")
            } else {
                ShortcutNote {
                    error: None,
                    warning: variants.contains(trigger).then(|| {
                        "Chỉ khác một dòng khác ở chữ hoa, chữ thường. Gõ đúng cách viết của \
                         dòng nào thì dòng đó bung."
                            .into()
                    }),
                }
            }
        })
        .collect()
}

/// The rows the engine gets: a trigger that can fire, not spelled exactly like an
/// earlier row. Rows are stored oldest first, so of two repeats the one added first
/// wins and a new row never takes its place.
pub(in crate::shell) fn firing(rows: &[Shortcut]) -> impl Iterator<Item = &Shortcut> {
    let mut seen = HashSet::with_capacity(rows.len());
    rows.iter()
        .filter(move |row| seen.insert(row.trigger.as_str()) && check_trigger(&row.trigger).is_ok())
}

/// Triggers another row spells in a different clean case (`tp` beside `TP`): what
/// [`funput_core::shortcut::compare_triggers`] calls a case variant.
fn case_variants(rows: &[Shortcut]) -> HashSet<&str> {
    let mut spellings: HashMap<String, Vec<&str>> = HashMap::with_capacity(rows.len());
    for row in rows {
        let trigger = row.trigger.as_str();
        if stored_case(trigger).is_none() {
            continue;
        }
        let known = spellings.entry(trigger.to_lowercase()).or_default();
        // At most the three clean cases, so this stays a handful of comparisons.
        if !known.contains(&trigger) {
            known.push(trigger);
        }
    }
    spellings
        .into_values()
        .filter(|known| known.len() > 1)
        .flatten()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use funput_core::shortcut::{TriggerOverlap, compare_triggers};

    fn rows(triggers: &[&str]) -> Vec<Shortcut> {
        let row = |trigger: &&str| Shortcut {
            trigger: (*trigger).into(),
            expansion: "nội dung".into(),
        };
        triggers.iter().map(row).collect()
    }

    /// The one pass answers what comparing every pair of rows would, on a table that
    /// mixes repeats, cases, empty rows and triggers that cannot fire.
    #[test]
    fn one_pass_agrees_with_comparing_every_pair() {
        let table = rows(&[
            "ct", "CT", "Ct", "ct", "", "iOS", "ios", "x.y", "X.Y", ";ct", ";CT", "đc", "Đc", "",
            "500", "vn", "x.y",
        ]);
        let notes = shortcut_notes(&table);
        let fires: Vec<_> = firing(&table).map(std::ptr::from_ref).collect();
        for (index, row) in table.iter().enumerate() {
            let valid = check_trigger(&row.trigger).is_ok();
            let repeats = table[..index].iter().any(|r| r.trigger == row.trigger);
            let variant = table
                .iter()
                .any(|r| compare_triggers(&r.trigger, &row.trigger) == TriggerOverlap::CaseVariant);
            let (note, name) = (&notes[index], &row.trigger);
            let error = !name.is_empty() && (!valid || repeats);
            assert_eq!(note.error.is_some(), error, "{index} {name:?}");
            assert_eq!(
                note.warning.is_some(),
                valid && !repeats && variant,
                "{index} {name:?}"
            );
            assert_eq!(
                fires.contains(&std::ptr::from_ref(row)),
                valid && !repeats,
                "{index} {name:?}"
            );
        }
    }
}
