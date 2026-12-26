//! The window's state, and every decision made from it.
//!
//! **One home for eight rules that used to live in two.** Which shape the window is
//! in, which source charset wins, what a picker index means, what happens when an
//! index is out of range — all of it is here, and all of it is testable without a
//! display. A shell mutates, calls [`Session::refresh`], and draws
//! [`Session::view`]; it decides nothing.
//!
//! # Two calls, not one
//!
//! `refresh()` does the work and `view()` only reads. Reads borrow `&self`, so a
//! shell holding this in a `RefCell` takes the narrow borrow; the expensive moment
//! is named, so a shell can put it on whichever thread it uses (GTK and Slint do not
//! agree); and a C door maps to it one call at a time, because no borrow crosses
//! that boundary.
//!
//! The cost is that a mutation without a `refresh()` leaves a stale view. Both
//! shells already end every callback with a redraw, which is what makes that safe.
//!
//! Charsets are **indices into [`charset::ALL`]** — see [`index`].

mod act;
mod casing;
mod pick;
mod query;
mod view;

use crate::batch::Entry;
use crate::casing::Casing;

pub use act::Job;
pub use view::{Glance, Mode, Row, Run, Unreadable, View, glance};

/// How many rows a shell is shown at once until it asks for more.
const WINDOW: usize = 500;

pub struct Session {
    pub(super) target: usize,
    pub(super) source: Option<usize>,
    pub(super) input: String,
    pub(super) files: Vec<Entry>,
    pub(super) unreadable: Vec<Unreadable>,
    pub(super) window: (usize, usize),
    pub(super) casing: Casing,
    /// The file of a batch that is being looked at.
    pub(super) focus: Option<usize>,
    turned: Option<pick::Turned>,
    view: View,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl Session {
    pub fn new() -> Self {
        Self {
            // Unicode by default: converting *to* it is what nearly everyone opening
            // this window came to do.
            target: 0,
            source: None,
            input: String::new(),
            files: Vec::new(),
            unreadable: Vec::new(),
            window: (0, WINDOW),
            casing: Casing::default(),
            focus: None,
            turned: None,
            view: View::default(),
        }
    }

    /// A fresh paste is a fresh document: what the user chose for the last one says
    /// nothing about this one, so it is identified again.
    pub fn set_input(&mut self, text: String) {
        self.input = text;
        self.source = None;
        // A new document is not the old one under a different name: the transforms
        // pressed on the last paragraph belong to it, exactly as its charset did.
        self.casing.clear();
        self.turned = None;
    }

    /// Take the result of a [`crate::scan`].
    ///
    /// Reading files is I/O and a session lives on the UI thread, so the crate hands
    /// the work out rather than doing it in place: a shell scans on whichever thread
    /// it uses and adopts the result here. That is also the only reason [`Scan`] is a
    /// type at all.
    pub fn adopt(&mut self, scan: crate::Scan) {
        self.input.clear();
        self.source = None;
        self.casing.clear();
        self.focus = None;
        self.turned = None;
        self.files = scan.entries;
        self.unreadable = scan.unreadable;
        // Back to the top of the list, but the cap the shell asked for survives: how
        // many rows it can build is the toolkit's business, not this document's.
        self.window = (0, self.window.1);
    }

    pub fn set_row_window(&mut self, first: usize, len: usize) {
        self.window = (first, len);
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Rebuild the view from the state. **The expensive call**: it converts the
    /// document, and every file in a batch, against the current target.
    pub fn refresh(&mut self) {
        self.resolve_source();
        self.view = view::build(self);
    }

    /// The view as of the last [`Session::refresh`]. Never computes.
    pub fn view(&self) -> &View {
        &self.view
    }
}

#[cfg(test)]
mod tests;
