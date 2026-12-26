//! Long expansions, typed after the keyboard hook has answered instead of inside it.
//!
//! `SendInput` walks every event through every keyboard hook on the machine, so a
//! gõ tắt of 2,000 characters keeps it busy for a third of a second (338 ms
//! measured). That is past `LowLevelHooksTimeout`: Windows stops waiting for the
//! hook, hands the app the Space that was meant to be swallowed, and lets the next
//! keys in between the letters still going out.
//!
//! So a long plan is posted to the pump and the hook returns at once. From then until
//! the last letter is out, the keys the user presses are held here, and typed again in
//! order afterwards, as if pressed at that moment.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;

use funput_desktop::{InjectPlan, TriggerKey};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{KBDLLHOOKSTRUCT, PostThreadMessageW, WM_APP};

use crate::background::inject::{self, HeldKey, REPLAY_TAG};

/// Posted to the hook thread. `WM_APP + 1` is the toggle's, `+ 2` the tray's.
pub(super) const WM_LONG_SEND: u32 = WM_APP + 3;

/// UTF-16 units a plan may have and still go out inside the hook, where nothing can
/// come between it and the next key. Around 35 ms by the measurement above.
const LONG: usize = 200;

struct Job {
    plan: InjectPlan,
    then: Option<TriggerKey>,
}

thread_local! {
    /// Whether keys are being held. The hook, the pump and everything here share one
    /// thread, and `SendInput` calls the hook again from inside itself.
    static HOLDING: Cell<bool> = const { Cell::new(false) };
    static JOB: RefCell<Option<Job>> = const { RefCell::new(None) };
    static HELD: RefCell<VecDeque<HeldKey>> = const { RefCell::new(VecDeque::new()) };
}

/// Type `plan`, then press `then`: at once when it is short, from the pump when it is
/// long. Called from inside the hook.
pub(super) fn send(plan: InjectPlan, then: Option<TriggerKey>) {
    let job = Job { plan, then };
    if job.plan.units.len() <= LONG {
        return run(&job);
    }
    HOLDING.set(true);
    JOB.set(Some(job));
    let posted = unsafe {
        PostThreadMessageW(
            GetCurrentThreadId(),
            WM_LONG_SEND,
            WPARAM::default(),
            LPARAM::default(),
        )
    };
    if posted.is_err() {
        run_pending(); // a full queue: late is still better than lost
    }
}

/// Keep this key for later if a long plan is still on its way out. `true` swallows it.
pub(super) fn hold(event: &KBDLLHOOKSTRUCT) -> bool {
    let hold = HOLDING.get() && event.dwExtraInfo != REPLAY_TAG;
    if hold {
        HELD.with_borrow_mut(|held| held.push_back(HeldKey::from(event)));
    }
    hold
}

/// Type what is waiting, then the keys pressed meanwhile, one at a time: a replayed
/// key goes through the hook like any other, and may well ask for a long plan itself.
pub(super) fn run_pending() {
    loop {
        if let Some(job) = JOB.take() {
            run(&job);
        } else if let Some(key) = HELD.with_borrow_mut(VecDeque::pop_front) {
            inject::replay(key);
        } else {
            break;
        }
    }
    HOLDING.set(false);
}

fn run(job: &Job) {
    inject::send_plan(&job.plan);
    if let Some(key) = job.then {
        inject::send_key(key);
    }
}
