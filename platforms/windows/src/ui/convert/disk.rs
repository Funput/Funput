//! Files in and out: opening them, saving a text, and converting a batch.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use funput_convert::Outcome;

use super::{view, worker};

thread_local! {
    /// Which run of a batch is on screen. One that is not says nothing any more.
    static RUN: Cell<u32> = const { Cell::new(0) };
    static FOLDER: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

/// Files arrived, dropped on the window or picked.
pub(super) fn open(paths: Vec<PathBuf>) {
    forget_run();
    view::with(|_, convert| {
        convert.set_open(-1);
        convert.set_side(1);
    });
    worker::replace(move |session| session.adopt(funput_convert::scan(&paths)));
}

pub(super) fn pick() {
    if let Some(paths) = rfd::FileDialog::new().pick_files() {
        open(paths);
    }
}

/// Bytes, not text. An old charset stores one byte for a letter, and the same characters
/// as UTF-8 would be a file that no old font reads back.
pub(super) fn save() {
    let picked = rfd::FileDialog::new()
        .set_file_name("chuyen-ma.txt")
        .add_filter("Văn bản", &["txt"])
        .save_file();
    let Some(path) = picked else {
        return;
    };
    worker::ask(move |session| {
        let Some(bytes) = session.save_bytes() else {
            return;
        };
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let note = match std::fs::write(&path, bytes) {
            Ok(()) => format!("Đã lưu {name}"),
            Err(error) => format!("Không lưu được: {error}"),
        };
        view::with_later(move |_, convert| convert.set_note(note.into()));
    });
}

/// Write the copies, on a thread of their own: meanwhile the files can still be looked at.
pub(super) fn convert() {
    let run = forget_run();
    view::with(|_, convert| {
        convert.set_note("".into());
        convert.set_done(0);
        convert.set_converting(true);
    });
    worker::ask(move |session| {
        let job = session.batch_job();
        std::thread::spawn(move || {
            let mut said = Instant::now();
            let outcome = job.run_with(|done| {
                // No more often than it can be seen.
                if said.elapsed() >= Duration::from_millis(40) {
                    said = Instant::now();
                    later(run, move |convert| convert.set_done(done as i32));
                }
            });
            later(run, move |convert| finish(convert, outcome));
        });
    });
}

fn finish(convert: &crate::Convert, outcome: Outcome) {
    convert.set_converting(false);
    convert.set_converted(outcome.dir.is_some());
    // That it is done, the button says.
    if outcome.skipped + outcome.failed > 0 {
        convert.set_note(funput_convert::report(&outcome).into());
    }
    FOLDER.set(outcome.dir);
}

pub(super) fn open_folder() {
    if let Some(folder) = FOLDER.with_borrow(Clone::clone) {
        let _ = open::that_detached(folder);
    }
}

/// The copies no longer are what is on screen. Returns the number of the next run.
pub(super) fn forget_run() -> u32 {
    RUN.set(RUN.get() + 1);
    view::with(|_, convert| {
        convert.set_converting(false);
        convert.set_converted(false);
    });
    RUN.get()
}

fn later(run: u32, act: impl FnOnce(&crate::Convert) + Send + 'static) {
    view::with_later(move |_, convert| {
        if RUN.get() == run {
            act(convert);
        }
    });
}
