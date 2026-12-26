//! What the window shows, made on the worker's thread and put on screen on this one.
//!
//! Nothing here decides anything. What the text is, what it costs and which shape the
//! window has all come from [`funput_convert::Session`], shared with the other platforms.

mod lists;
mod marks;

use std::cell::RefCell;

use funput_convert::{Glance, Mode, Run, Session, View};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel, Weak};

use super::worker;
use crate::{Convert, ConvertMode, ConvertWindow, Look};

thread_local! {
    pub(in crate::ui::convert) static WINDOW: RefCell<Option<Weak<ConvertWindow>>> = const { RefCell::new(None) };
}

/// Do something with the window, if it is still there.
pub(super) fn with(act: impl FnOnce(&ConvertWindow, &Convert)) {
    let window = WINDOW.with(|cell| cell.borrow().as_ref().and_then(Weak::upgrade));
    if let Some(window) = window {
        act(&window, &window.global::<Convert>());
    }
}

/// The same from another thread.
pub(super) fn with_later(act: impl FnOnce(&ConvertWindow, &Convert) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || with(act));
}

pub(super) fn set_busy() {
    with(|_, convert| convert.set_busy(true));
}

/// Everything about the session that the window shows.
pub(super) struct Shown {
    view: View,
    glance: Glance,
    read_as: Vec<String>,
    written_as: Vec<String>,
    marks: Vec<Run>,
    /// The document for the window's own field, and whether it is all there. Only of one
    /// that was not there before: what is in the field is the user's.
    page: Option<(String, bool)>,
    changes: u64,
}

impl Shown {
    pub(super) fn of(session: &Session, fresh: bool, changes: u64) -> Self {
        let view = session.view().clone();
        Self {
            glance: session.glance(),
            read_as: session.read_as_each(),
            written_as: session.written_as_each(),
            marks: match view.brief.is_empty() {
                true => Vec::new(),
                false => session.marked(),
            },
            page: (fresh || view.mode == Mode::Files).then(|| session.page()),
            changes,
            view,
        }
    }
}

pub(super) fn show(shown: &Shown) {
    let latest = worker::is_latest(shown.changes);
    // A new document is shown even so: the view after this one does not bring its text.
    if latest || shown.page.is_some() {
        with(|window, convert| {
            put(window, convert, shown);
            convert.set_busy(!latest);
        });
    }
}

fn put(window: &ConvertWindow, convert: &Convert, shown: &Shown) {
    let view = &shown.view;
    let mode = match view.mode {
        Mode::Files => ConvertMode::Files,
        Mode::Text => ConvertMode::Text,
        // All of it was deleted to write something else: the field stays.
        Mode::Empty if shown.page.is_none() => convert.get_mode(),
        Mode::Empty => ConvertMode::Empty,
    };
    if mode == ConvertMode::Empty {
        convert.set_note(funput_convert::unreadable_line(&view.unreadable).into());
        return convert.set_mode(mode);
    }

    convert.set_offered(false);
    convert.set_before((&shown.glance.before).into());
    convert.set_after((&shown.glance.after).into());
    convert.set_read_as(strings(&shown.read_as));
    convert.set_written_as(strings(&shown.written_as));
    convert.set_source(position(view.source));
    convert.set_target(position(Some(view.target)));
    convert.set_can_turn(view.mode == Mode::Text && !view.from_file && view.source.is_some());
    if let Some((text, whole)) = &shown.page {
        convert.set_text(text.into());
        convert.set_fixed(view.from_file || !whole);
        convert.set_start_only(!whole);
    }
    convert.set_note(funput_convert::unreadable_line(&view.unreadable).into());
    convert.set_result((&view.output_preview).into());
    let marked = marks::styled(&shown.marks, window.global::<Look>().get_warning());
    convert.set_has_marks(marked.is_some());
    convert.set_marked(marked.unwrap_or_default());
    convert.set_warning((&view.brief).into());
    convert.set_cases(ModelRc::new(VecModel::from(lists::cases(&view.transforms))));
    convert.set_cases_on(view.transforms.len() as i32);
    convert.set_files(ModelRc::new(VecModel::from(lists::files(view))));
    convert.set_ready(view.ready as i32);
    convert.set_mode(mode);
}

/// Slint counts in `int`, with -1 for none.
fn position(index: Option<usize>) -> i32 {
    index.and_then(|i| i32::try_from(i).ok()).unwrap_or(-1)
}

pub(super) fn strings(from: &[impl AsRef<str>]) -> ModelRc<SharedString> {
    let strings: Vec<_> = from.iter().map(|text| text.as_ref().into()).collect();
    ModelRc::new(VecModel::from(strings))
}
