//! The three steps of an update, as the Funput page drives them.
//!
//! All of them run off the main thread, since network and file I/O must not block the
//! Slint loop or the keyboard hook, and report back by marshalling onto the event loop.
//! The found update is stashed between "check" and "install" so the UI callback can stay
//! argument-free.

use std::sync::Mutex;

use crate::shared::packaged;
use crate::shared::update::{self, Manifest};
use crate::ui;

/// How far the updater has come, with what there is to say about it.
#[derive(Debug)]
pub enum UpdateStep {
    /// Microsoft Store updates this build; there is nothing for us to do.
    Store,
    Checking,
    Latest,
    /// This version can be had.
    Available(String),
    /// So many percent of it are here.
    Downloading(u8),
    /// In place, and used from the next start.
    Ready,
    Failed(update::Error),
}

/// The update found by the last check, waiting for the user's "Cập nhật".
static PENDING_UPDATE: Mutex<Option<Manifest>> = Mutex::new(None);

/// Ask the GitHub Release feed for a newer build.
pub fn check_for_updates() {
    if packaged::is_packaged() {
        report(UpdateStep::Store);
        return;
    }
    report(UpdateStep::Checking);
    std::thread::spawn(|| {
        let found = update::fetch_manifest()
            .map(|manifest| Some(manifest).filter(|m| update::is_newer(&m.version)));
        report(match found {
            Ok(newer) => {
                let step = newer.as_ref().map_or(UpdateStep::Latest, |m| {
                    UpdateStep::Available(m.version.clone())
                });
                *PENDING_UPDATE.lock().unwrap() = newer;
                step
            }
            Err(error) => failed(error),
        });
    });
}

/// Download, verify, and swap in the update that was found. Starting it waits for the
/// user's "Mở lại Funput".
pub fn install_update() {
    let Some(manifest) = to_install(packaged::is_packaged()) else {
        return;
    };
    report(UpdateStep::Downloading(0));
    std::thread::spawn(move || {
        let on_percent = |percent| report(UpdateStep::Downloading(percent));
        let outcome =
            update::download(&manifest.url, manifest.length, on_percent).and_then(|bytes| {
                update::verify(&bytes, &manifest.ed_signature)?;
                update::stage_and_replace(&bytes)
            });
        report(outcome.map_or_else(failed, |()| UpdateStep::Ready));
    });
}

/// The update that was found. A Store build has none to install, whatever asks for it.
fn to_install(packaged: bool) -> Option<Manifest> {
    if packaged {
        return None;
    }
    PENDING_UPDATE.lock().unwrap().clone()
}

/// The page has room for one short line about it. The details go to stderr.
fn failed(error: update::Error) -> UpdateStep {
    eprintln!("Funput: update failed: {error:?}");
    UpdateStep::Failed(error)
}

/// Relaunch into the freshly installed build (no log-out needed: it is a plain tray
/// process). Never returns.
pub fn relaunch_after_update() {
    ui::terminate_parent_for_update();
    update::relaunch();
}

/// Show a step in the Settings window, from any thread.
fn report(step: UpdateStep) {
    let _ = slint::invoke_from_event_loop(move || ui::set_update_state(step));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Microsoft Store updates its own build.
    #[test]
    fn a_store_build_never_installs_an_update() {
        *PENDING_UPDATE.lock().unwrap() = Some(Manifest {
            version: "9.0.0".into(),
            url: "https://example.com/Funput-9.0.0.exe".into(),
            ed_signature: String::new(),
            length: 1,
        });
        assert!(to_install(true).is_none());
        assert!(to_install(false).is_some());
    }
}
