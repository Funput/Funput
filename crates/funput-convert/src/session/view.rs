//! Everything the window shows, as plain owned values.
//!
//! **No field is derived and none holds a borrow.** That is not tidiness: it is what
//! lets a C door hand this over one accessor at a time, since no reference crosses
//! that boundary. Adding a method here that computes something would quietly make
//! the door stop being mechanical.
//!
//! Charsets are indices; paths are names. Both for the same reason.

use crate::batch::{self, Entry};
use crate::casing;
use crate::text;

use super::Session;
use crate::at;

mod marks;
mod peek;
mod rows;

pub use marks::Run;
pub use peek::{Glance, glance};
pub use rows::Row;

/// Which of the three shapes the window is in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    /// Nothing yet: the drop zone.
    #[default]
    Empty,
    /// A pasted paragraph — **or exactly one file**. One file has nothing to compare
    /// against, so a one-row table would hide the thing the user actually wants to
    /// see; it gets the before/after panes instead.
    Text,
    /// Two or more files: a table, because the interesting thing is that the rows
    /// differ.
    Files,
}

/// A file that could not be read, and why.
///
/// **Named, not counted.** Ten files dropped and eight rows shown is a question the
/// user cannot answer from a number — and the reason separates "fix the permissions"
/// from "that file is not what you think it is".
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unreadable {
    pub name: String,
    pub reason: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct View {
    pub mode: Mode,
    pub target: usize,
    /// The source charset, stated rather than asked for. `None` means nothing could
    /// state it, and the shell must ask.
    pub source: Option<usize>,
    pub from_file: bool,
    pub file_name: Option<String>,
    /// The left pane — **`None` when the shell's own buffer is authoritative**.
    ///
    /// A pasted paragraph belongs to the user: writing it back on every redraw would
    /// send the caret home and, in GTK, read as a fresh paste that forgets the
    /// detected charset. A file's text belongs here, and is read-only on screen. Both
    /// shells had this rule as an ad-hoc latch; this is the rule itself.
    pub input_preview: Option<String>,
    pub output_preview: String,
    pub warning: String,
    /// The same in a few words, for a shell that also shows where: see [`Session::marked`].
    pub brief: String,
    /// The rows in the current window — see [`Session::set_row_window`].
    pub rows: Vec<Row>,
    pub rows_first: usize,
    pub rows_total: usize,
    pub out_dir: String,
    /// How many files a charset was settled for, over the **whole** batch.
    pub ready: usize,
    /// The transforms pressed so far, in order, as positions in `casing::ALL`.
    /// Empty means the document is going out as it came in.
    pub transforms: Vec<usize>,
    /// The two switches, named so that **off is what a fresh window means** — which
    /// is what lets this struct keep deriving `Default`.
    pub keep_d: bool,
    pub flatten_caps: bool,
    pub unreadable: Vec<Unreadable>,
}

pub(super) fn build(session: &Session) -> View {
    let target = at(session.target);
    let (text, rendered) = match session.conversion() {
        Some((text, from, to)) => (text, Some(casing::render(text, from, &session.casing, to))),
        None => (session.text(), None),
    };
    let open = session.open_file();
    let (warning, brief) = match (&rendered, session.source_index()) {
        (Some(r), Some(from)) => (
            text::warning(&r.cost, at(from), target),
            text::brief(&r.cost, target),
        ),
        _ => Default::default(),
    };
    View {
        mode: session.mode(),
        target: session.target,
        source: session.source_index(),
        from_file: open.is_some(),
        file_name: open.map(Entry::name),
        // A pasted paragraph is the shell's; a file's text is ours to show.
        input_preview: open.map(|_| text::capped(text)),
        // With nothing settled, show the document back rather than convert it under
        // a guess — a wrong guess dressed up as a result is what this window exists
        // to prevent.
        output_preview: text::capped(rendered.as_ref().map_or(text, |r| &r.text)),
        warning,
        brief,
        rows: rows::rows(session, target),
        rows_first: session.window.0,
        rows_total: session.files.len(),
        out_dir: batch::out_dir_label(&session.files),
        ready: batch::ready(&session.files),
        transforms: session.casing.indices(),
        keep_d: !session.casing.options().d_to_ascii,
        flatten_caps: !session.casing.options().keep_all_caps,
        unreadable: session.unreadable.clone(),
    }
}
