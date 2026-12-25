//! The three-step update flow, as the Funput page drives it.
//!
//! All three steps run off the main thread — network and file I/O must not block
//! the Slint loop or the keyboard hook — and report progress back by marshalling
//! onto the event loop. The found update is stashed between "check" and "install"
//! so the UI callback can stay argument-free.

use std::sync::Mutex;

use crate::shared::packaged;
use crate::shared::update::{self, Manifest};
use crate::{UpdateState, ui};

/// The update found by the last check, awaiting the user's "Tải và cài đặt".
static PENDING_UPDATE: Mutex<Option<Manifest>> = Mutex::new(None);

/// Check the GitHub Release feed for a newer build. Drives the Funput page through
/// `checking` → `available`/`latest`/`failed`.
pub fn check_for_updates() {
    if packaged::is_packaged() {
        set_update_ui(UpdateState::Store, "", "");
        return;
    }
    set_update_ui(UpdateState::Checking, "", "");
    std::thread::spawn(|| match update::fetch_manifest() {
        Ok(manifest) if update::is_newer(&manifest.version) => {
            let version = manifest.version.clone();
            *PENDING_UPDATE.lock().unwrap() = Some(manifest);
            set_update_ui(UpdateState::Available, &version, "");
        }
        Ok(_) => {
            *PENDING_UPDATE.lock().unwrap() = None;
            set_update_ui(UpdateState::Latest, "", "");
        }
        Err(e) => set_update_ui(UpdateState::Failed, "", &e.to_string()),
    });
}

/// Download, verify, and swap in the pending update. Drives the Funput page through
/// `downloading` → `ready`/`failed`. The relaunch waits for the user's confirmation.
pub fn install_update() {
    if packaged::is_packaged() {
        return;
    }
    let Some(manifest) = PENDING_UPDATE.lock().unwrap().clone() else {
        return;
    };
    set_update_ui(UpdateState::Downloading, &manifest.version, "");
    std::thread::spawn(move || {
        let outcome = update::download(&manifest.url, manifest.length).and_then(|bytes| {
            update::verify(&bytes, &manifest.ed_signature)?;
            update::stage_and_replace(&bytes)
        });
        match outcome {
            Ok(()) => set_update_ui(UpdateState::Ready, &manifest.version, ""),
            Err(e) => set_update_ui(UpdateState::Failed, "", &e.to_string()),
        }
    });
}

/// Relaunch into the freshly installed build (no log-out needed — it is a plain
/// tray process). Never returns.
pub fn relaunch_after_update() {
    ui::terminate_parent_for_update();
    update::relaunch();
}

/// Push an update state onto the Settings window from any thread.
fn set_update_ui(state: UpdateState, version: &str, message: &str) {
    let (version, message) = (version.to_owned(), message.to_owned());
    let _ = slint::invoke_from_event_loop(move || {
        ui::set_update_state(state, &version, &message);
    });
}
