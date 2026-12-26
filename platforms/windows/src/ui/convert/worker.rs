//! The session, on a thread of its own.
//!
//! Converting takes as long as the document is long, and so does reading it, measuring it
//! and copying it. On the thread that draws, the window hangs for all of that time and
//! Windows calls it Not Responding. So the session never comes near that thread: it is
//! handed what to do, one thing after another, and sends back what to show.

use std::cell::Cell;
use std::sync::mpsc::{Receiver, Sender, channel};

use funput_convert::Session;

use super::view::{self, Shown};

enum Order {
    /// A change, and whether it puts another document on screen.
    Change(Box<dyn FnOnce(&mut Session) + Send>, bool),
    Ask(Box<dyn FnOnce(&Session) + Send>),
}

thread_local! {
    /// Started by the first order.
    static ORDERS: Sender<Order> = start();
    static CHANGES: Cell<u64> = const { Cell::new(0) };
}

/// Change something about the document on screen, and show what comes of it.
pub(super) fn change(what: impl FnOnce(&mut Session) + Send + 'static) {
    send(Order::Change(Box::new(what), false));
}

/// Put another document on screen.
pub(super) fn replace(what: impl FnOnce(&mut Session) + Send + 'static) {
    send(Order::Change(Box::new(what), true));
}

/// Do something with the document, as all the changes before this have left it.
pub(super) fn ask(what: impl FnOnce(&Session) + Send + 'static) {
    send(Order::Ask(Box::new(what)));
}

/// Whether a view made after this many changes is what was last asked for. If not,
/// another one is on its way.
pub(super) fn is_latest(changes: u64) -> bool {
    CHANGES.get() == changes
}

fn send(order: Order) {
    if matches!(order, Order::Change(..)) {
        CHANGES.set(CHANGES.get() + 1);
        view::set_busy();
    }
    // Only fails if the thread has died, and with it what the order was about.
    let _ = ORDERS.with(|orders| orders.send(order));
}

fn start() -> Sender<Order> {
    let (sender, orders) = channel();
    std::thread::spawn(move || work(&orders));
    sender
}

fn work(orders: &Receiver<Order>) {
    let mut session = Session::new();
    let mut changes = 0;
    while let Ok(first) = orders.recv() {
        let (mut show, mut stale, mut fresh) = (false, false, false);
        // All that has gathered meanwhile, so that of a word typed quickly only the last
        // letter is waited for.
        for order in std::iter::once(first).chain(orders.try_iter()) {
            match order {
                Order::Change(what, replaces) => {
                    what(&mut session);
                    changes += 1;
                    fresh |= replaces;
                    (show, stale) = (true, true);
                }
                Order::Ask(what) => {
                    if std::mem::take(&mut stale) {
                        session.refresh();
                    }
                    what(&session);
                }
            }
        }
        if stale {
            session.refresh();
        }
        if show {
            let shown = Shown::of(&session, fresh, changes);
            let _ = slint::invoke_from_event_loop(move || view::show(&shown));
        }
    }
}
