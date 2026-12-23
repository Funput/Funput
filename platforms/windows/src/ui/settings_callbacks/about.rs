//! "Giới thiệu": links, updates, and the licences of what ships inside the app.

use slint::ComponentHandle;

use crate::shared::commands;
use crate::{Licenses, SettingsWindow};

const BE_VIETNAM_PRO: &str = include_str!("../../../ui/fonts/be-vietnam-pro-OFL.txt");

pub(super) fn wire(window: &SettingsWindow) {
    // A Windows checkout may have given the file CRLF line ends.
    let font = BE_VIETNAM_PRO.replace('\r', "");
    window.global::<Licenses>().set_be_vietnam_pro(font.into());

    window.on_open_link(|url| commands::open_url(url.as_str()));
    window.on_check_update(commands::check_for_updates);
    window.on_install_update(commands::install_update);
    window.on_relaunch_now(commands::relaunch_after_update);
}
