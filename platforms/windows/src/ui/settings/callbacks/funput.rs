//! "Funput": updates, links, the licences of what ships inside the app, and what is done
//! with files, in [`transfer`].

mod transfer;

use slint::ComponentHandle;

use crate::shared::commands;
use crate::shared::packaged;
use crate::{About, SettingsWindow, UpdateState};

pub(in crate::ui::settings) use transfer::notice;

const BE_VIETNAM_PRO: &str = include_str!("../../../../ui/fonts/be-vietnam-pro-OFL.txt");

pub(super) fn wire(window: &SettingsWindow) {
    let page = window.global::<About>();
    page.set_version(env!("CARGO_PKG_VERSION").into());
    // A Windows checkout may have given the file CRLF line ends.
    page.set_licenses(BE_VIETNAM_PRO.replace('\r', "").into());
    page.on_open_link(|url| commands::open_url(url.as_str()));
    page.on_check_update(commands::check_for_updates);
    page.on_install_update(commands::install_update);
    page.on_relaunch_now(commands::relaunch_after_update);

    // Microsoft Store updates its own builds.
    if packaged::is_packaged() {
        page.set_update(UpdateState::Store);
    }

    transfer::wire(window);
}

/// Show where the updater is.
pub(in crate::ui::settings) fn show_update(
    window: &SettingsWindow,
    state: UpdateState,
    version: &str,
    error: &str,
) {
    let page = window.global::<About>();
    page.set_update(state);
    page.set_update_version(version.into());
    page.set_update_error(error.into());
}
