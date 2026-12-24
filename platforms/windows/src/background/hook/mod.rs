//! The Win32 hooks that drive the engine, and the message pump they run on.
//!
//! Three OS callbacks feed the shell: the keystrokes themselves and the clicks that
//! move the caret, both in [`input`], and the focused app changing, in
//! [`foreground`]. All three are bare `extern "system"` functions with no user
//! pointer, so they reach the engine through [`crate::shared::shell`]'s
//! process-global state.
//!
//! [`access_keys`] is state the three share rather than a callback: whether a lone
//! Alt tap has handed the keys to the focused app's menus, which each hook can see
//! end in its own way.
//!
//! Everything runs on the background process's main thread, which must own a
//! message loop — `WH_KEYBOARD_LL` requires one, and the tray shares it.

mod access_keys;
mod foreground;
mod input;
mod long_send;
mod settings_watch;
mod thread_message;
mod toggle;

use std::sync::atomic::AtomicBool;

use windows::Win32::UI::Accessibility::SetWinEventHook;
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, EVENT_SYSTEM_FOREGROUND, MSG, PM_REMOVE, PeekMessageW, PostQuitMessage,
    TranslateMessage, WINEVENT_OUTOFCONTEXT, WM_QUIT,
};

use crate::background::instance::{self, WaitKind};
use crate::background::tray;
use crate::ui;

pub use toggle::set_on_toggle;

/// Whether the focused window belongs to Funput itself. Written by [`foreground`],
/// read by the keyboard hook: our own Settings fields compose in-process, so the
/// global hook must leave their keystrokes alone.
static FOREGROUND_IS_FUNPUT: AtomicBool = AtomicBool::new(false);

/// Install the hooks and tray on the current thread, then run their Win32 message
/// pump until the tray's Quit command posts `WM_QUIT`.
pub fn run() {
    if let Err(error) = input::install() {
        eprintln!("Funput: failed to install keyboard hook: {error}");
        return;
    }
    unsafe {
        // Also watch foreground changes for per-app VI/EN auto-switch. An OUT_OF_CONTEXT
        // WinEvent hook is delivered to this thread's message queue (same pump below),
        // so its callback shares the engine via `shell` with no extra synchronization.
        let _win_event = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None, // OUT_OF_CONTEXT: no DLL module
            Some(foreground::win_event_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        );

        // The tray lives on this thread too, so its menu/click messages flow through
        // the same pump and its events can be drained right after each dispatch.
        tray::install();

        // Wait on the activate Event, the current UI child, and the thread queue
        // together: a second Funput.exe launch must open Settings while the pump is
        // idle, and the Control Center reports the button the user pressed through
        // its exit code, which reaches us only by waiting on its handle.
        let mut msg = MSG::default();
        loop {
            // Re-read every turn: reaping one child can spawn the next (flyout →
            // Settings), so the handle to wait on changes as we go. While a child
            // runs, a timer follows the settings it writes for the tray icon; see
            // [`settings_watch`].
            let child = ui::current_child_handle();
            settings_watch::set_open(child.is_some());
            match instance::wait_activate_message_or_child(child) {
                WaitKind::Activate => {
                    ui::launch_settings(false);
                }
                WaitKind::ChildExited => {
                    ui::reap_ui_child();
                }
                WaitKind::Message => {
                    while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                        if msg.message == WM_QUIT {
                            return;
                        }
                        if thread_message::handle(&msg) {
                            continue;
                        }
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                        tray::drain_events();
                    }
                }
                WaitKind::Failed => return,
            }
        }
    }
}

/// Put the input hooks in place again: ahead of any installed since, and working if
/// Windows had dropped them. Called on the hook/tray thread.
pub fn reinstall() {
    if let Err(error) = input::install() {
        eprintln!("Funput: failed to reinstall keyboard hook: {error}");
    }
}

/// Stop the background message loop. Called on the hook/tray thread.
pub fn quit() {
    unsafe { PostQuitMessage(0) };
}
