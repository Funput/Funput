//! The Chuyển mã window: paste a text or drop files, and convert them.
//!
//! Runs in its own short-lived process like Settings; see [`crate::ui`]. This file opens
//! the window and wires it. Every decision a callback would otherwise make belongs to
//! [`funput_convert::Session`], shared with the other platforms so that they cannot drift.
//!
//! - [`worker`]: the thread the session lives on.
//! - [`view`]: everything the window shows of it, lost letters marked.
//! - [`clipboard`]: text pasted and copied.
//! - [`disk`]: files opened, saved and converted.
//! - [`win32`]: the two things Slint cannot do, dropped files and the clipboard.

mod clipboard;
mod disk;
mod view;
mod win32;
mod worker;

use slint::ComponentHandle;
use slint::winit_030::winit::event::WindowEvent;
use slint::winit_030::{EventResult, WinitWindowAccessor};

use crate::ui::common;
use crate::{Convert, ConvertMode, ConvertWindow, Look};

/// What this window does, in its own words: for the picture, when nothing better was copied.
const OWN_WORDS: (&str, &str) = ("TiÕng ViÖt", "Tiếng Việt");

pub(super) fn open() {
    let window = ConvertWindow::new().expect("create convert window");
    window.global::<Look>().set_motion(common::look::motion());
    let names = funput_convert::charset_names();
    window
        .global::<Convert>()
        .set_charsets(view::strings(&names));
    view::WINDOW.set(Some(window.as_weak()));
    wire(&window);
    wait_for_a_document();
    let _ = window.show();
    common::look::tint_caption(&window);

    // winit has not created the native window yet when `show()` returns, so there is
    // nothing to drop files on before the event loop has turned once.
    let weak = window.as_weak();
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(window) = weak.upgrade() {
            win32::accept(window.window(), disk::open);
        }
    });
    common::center_on_open(&window);
    common::set_icon(&window);
    window.window().on_winit_window_event(|native, event| {
        common::follow_monitor(native, event);
        // Back from where something may just have been copied.
        if matches!(event, WindowEvent::Focused(true)) {
            clipboard::look();
        }
        EventResult::Propagate
    });
    worker::change(|session| session.set_row_window(0, usize::MAX));
}

fn wire(window: &ConvertWindow) {
    let convert = window.global::<Convert>();
    convert.on_paste(clipboard::paste);
    convert.on_paste_over(clipboard::paste_over);
    convert.on_corrected(|| {
        view::with(|_, convert| {
            let text = convert.get_text().to_string();
            edit(move |session| session.amend_input(text));
        });
    });
    convert.on_leave(|| {
        disk::forget_run();
        wait_for_a_document();
        worker::replace(|session| {
            session.reset();
            session.set_row_window(0, usize::MAX);
        });
    });

    convert.on_pick_source(|index| edit(move |s| s.pick_source(usize::try_from(index).ok())));
    convert.on_pick_target(|index| edit(move |s| s.set_target(at(index))));
    convert.on_press_case(|index| edit(move |s| s.apply_transform(at(index))));
    convert.on_turn(|| {
        view::with(|_, convert| convert.set_side(1));
        worker::replace(funput_convert::Session::turn);
    });
    convert.on_copy(clipboard::copy);
    // The same document in other colours.
    convert.on_repaint(|| worker::change(|_| {}));

    convert.on_open_file(|index| {
        view::with(|_, convert| {
            convert.set_open(index);
            convert.set_side(1);
        });
        worker::change(move |s| s.focus(usize::try_from(index).ok()));
    });
    convert.on_pick_files(disk::pick);
    convert.on_save(disk::save);
    convert.on_convert_files(disk::convert);
    convert.on_open_folder(disk::open_folder);
}

/// A change to what comes out, so that the copies made before are no longer it.
fn edit(what: impl FnOnce(&mut funput_convert::Session) + Send + 'static) {
    disk::forget_run();
    view::with(|_, convert| convert.set_copied(false));
    worker::change(what);
}

fn at(index: i32) -> usize {
    usize::try_from(index).unwrap_or(0)
}

/// The picture alone, with the name of what the window does on it.
fn wait_for_a_document() {
    view::with(|_, convert| {
        convert.set_mode(ConvertMode::Empty);
        convert.set_open(-1);
        convert.set_side(1);
        convert.set_offered(false);
        convert.set_before(OWN_WORDS.0.into());
        convert.set_after(OWN_WORDS.1.into());
    });
    clipboard::look();
}
