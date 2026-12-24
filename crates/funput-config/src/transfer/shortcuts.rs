//! Merging the gõ tắt rows of a document into the table.

use std::collections::HashMap;

use funput_core::shortcut::check_trigger;

use crate::settings::{Settings, Shortcut};

use super::document::PortableShortcut;
use super::error::ImportSummary;

/// Merge by `trigger`: a matching trigger takes the incoming expansion, a new one
/// is appended. Existing triggers absent from the file survive. A row whose
/// trigger can never fire is left out and counted, rather than stored dead.
pub(super) fn merge_shortcuts(
    s: &mut Settings,
    incoming: &[PortableShortcut],
    summary: &mut ImportSummary,
) {
    // Trigger to the row that holds it: the first of a repeat, which is the one that fires.
    let mut held = HashMap::with_capacity(s.shortcuts.len() + incoming.len());
    for (index, row) in s.shortcuts.iter().enumerate() {
        held.entry(row.trigger.clone()).or_insert(index);
    }
    for item in incoming {
        if check_trigger(&item.trigger).is_err() {
            summary.shortcuts_skipped += 1;
            continue;
        }
        // A passage from a Windows file breaks its lines with CRLF; the table keeps LF.
        let expansion = item.expansion.replace("\r\n", "\n");
        if let Some(&index) = held.get(&item.trigger) {
            let existing = &mut s.shortcuts[index];
            if existing.expansion != expansion {
                existing.expansion = expansion;
                summary.shortcuts_updated += 1;
            }
        } else {
            held.insert(item.trigger.clone(), s.shortcuts.len());
            s.shortcuts.push(Shortcut {
                trigger: item.trigger.clone(),
                expansion,
            });
            summary.shortcuts_added += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn incoming(trigger: &str, expansion: &str) -> PortableShortcut {
        PortableShortcut {
            trigger: trigger.into(),
            expansion: expansion.into(),
        }
    }

    /// A file that repeats a trigger ends with its last content, and a table that already
    /// holds a repeat has the row that fires updated.
    #[test]
    fn a_repeat_goes_to_the_row_that_fires() {
        let mut settings = Settings::default();
        for expansion in ["một", "hai"] {
            settings.shortcuts.push(Shortcut {
                trigger: "a".into(),
                expansion: expansion.into(),
            });
        }
        let mut summary = ImportSummary::default();
        let file = [
            incoming("a", "ba"),
            incoming("b", "x"),
            incoming("b", "y\r\nz"),
        ];
        merge_shortcuts(&mut settings, &file, &mut summary);

        let contents: Vec<_> = settings.shortcuts.iter().map(|s| &*s.expansion).collect();
        assert_eq!(contents, ["ba", "hai", "y\nz"]);
        assert_eq!((summary.shortcuts_added, summary.shortcuts_updated), (1, 2));
    }
}
