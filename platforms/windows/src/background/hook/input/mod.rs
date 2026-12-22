//! The two hooks that see input before the app does, and putting them in place.
//!
//! [`keyboard`] handles the keystrokes themselves, [`mouse`] the clicks that move the
//! caret. [`install`] can run again at any time, because a hook does not stay as good
//! as new:
//!   * Windows asks the hook installed last first, so a program opened after Funput
//!     that hooks the keyboard too gets every key ahead of it (#809).
//!   * Windows drops a hook whose callback overruns `LowLevelHooksTimeout` too often,
//!     and tells no one.
//!
//! A new hook in place of the old one is first again, and works again.

mod keyboard;
mod mouse;

use std::cell::RefCell;

use windows::Win32::Foundation::HINSTANCE;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    HHOOK, HOOKPROC, SetWindowsHookExW, WH_KEYBOARD_LL, WH_MOUSE_LL, WINDOWS_HOOK_ID,
};
use windows::core::{Owned, Result};

/// A hook in place. Dropping the handle takes the hook out.
type Slot = RefCell<Option<Owned<HHOOK>>>;

thread_local! {
    /// With the thread that installed them: that is the one Windows calls them on.
    static KEYBOARD: Slot = const { RefCell::new(None) };
    static MOUSE: Slot = const { RefCell::new(None) };
}

/// Install both hooks on this thread, or replace the ones it installed before.
///
/// Fails when Windows refuses the keyboard hook. One already in place then stays.
pub(super) fn install() -> Result<()> {
    let keyboard = || set_hook(WH_KEYBOARD_LL, Some(keyboard::keyboard_proc));
    KEYBOARD.with(|slot| renew(slot, keyboard))?;

    let mouse = || set_hook(WH_MOUSE_LL, Some(mouse::mouse_proc));
    if let Err(error) = MOUSE.with(|slot| renew(slot, mouse)) {
        // Not worth failing for: typing works without it, only a click no longer ends
        // the word being composed.
        eprintln!("Funput: failed to install mouse hook: {error}");
    }
    Ok(())
}

/// Put a new hook in `slot`. The old one goes only once the new one is in, so no key
/// slips by in between, and it stays if Windows refuses the new one.
fn renew<H>(slot: &RefCell<Option<H>>, install: impl FnOnce() -> Result<H>) -> Result<()> {
    let new = install()?;
    drop(slot.replace(Some(new)));
    Ok(())
}

fn set_hook(kind: WINDOWS_HOOK_ID, callback: HOOKPROC) -> Result<Owned<HHOOK>> {
    // SAFETY: `callback` lives as long as the process, and the handle is new, so its
    // owner here is the only one.
    unsafe {
        let module = GetModuleHandleW(None)?;
        let hook = SetWindowsHookExW(kind, callback, Some(HINSTANCE(module.0)), 0)?;
        Ok(Owned::new(hook))
    }
}

#[cfg(test)]
mod tests {
    use windows::core::Error;

    use super::*;

    /// A stand-in for a hook that logs when it goes in and when it is taken out.
    struct Fake<'a> {
        name: &'static str,
        log: &'a RefCell<Vec<String>>,
    }

    impl<'a> Fake<'a> {
        fn put_in(name: &'static str, log: &'a RefCell<Vec<String>>) -> Self {
            log.borrow_mut().push(format!("{name} in"));
            Self { name, log }
        }
    }

    impl Drop for Fake<'_> {
        fn drop(&mut self) {
            self.log.borrow_mut().push(format!("{} out", self.name));
        }
    }

    #[test]
    fn the_old_hook_goes_only_once_the_new_one_is_in() {
        let log = RefCell::default();
        let slot = RefCell::new(None);
        renew(&slot, || Ok(Fake::put_in("first", &log))).expect("installs");
        renew(&slot, || Ok(Fake::put_in("second", &log))).expect("replaces");
        assert_eq!(*log.borrow(), ["first in", "second in", "first out"]);
    }

    #[test]
    fn a_refused_hook_leaves_the_old_one_in() {
        let log = RefCell::default();
        let slot = RefCell::new(None);
        renew(&slot, || Ok(Fake::put_in("first", &log))).expect("installs");
        assert!(renew(&slot, || Err(Error::empty())).is_err());
        assert_eq!(*log.borrow(), ["first in"]);
    }
}
