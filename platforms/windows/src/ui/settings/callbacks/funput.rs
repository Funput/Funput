//! "Funput": updates, links, and the licences of the app and of what ships inside it.

use slint::{ComponentHandle, ModelRc};

use crate::shared::commands::{self, UpdateStep};
use crate::shared::packaged;
use crate::{About, License, SettingsWindow, UpdateState};

/// Each under the name it is shown with.
const LICENSES: [(&str, &str); 2] = [
    (
        "Funput, MIT License",
        include_str!("../../../../../../LICENSE"),
    ),
    (
        "Phông chữ Be Vietnam Pro, SIL Open Font License 1.1",
        include_str!("../../../../ui/fonts/be-vietnam-pro-OFL.txt"),
    ),
];

pub(super) fn wire(window: &SettingsWindow) {
    let page = window.global::<About>();
    page.set_version(env!("CARGO_PKG_VERSION").into());
    // A Windows checkout may have given the files CRLF line ends.
    page.set_licenses(ModelRc::from(LICENSES.map(|(name, text)| License {
        name: name.into(),
        text: text.replace('\r', "").trim_end().into(),
    })));
    page.on_open_link(|url| commands::open_url(url.as_str()));
    page.on_check_update(commands::check_for_updates);
    page.on_install_update(commands::install_update);
    page.on_relaunch_now(commands::relaunch_after_update);
    if packaged::is_packaged() {
        show_update(window, UpdateStep::Store);
    }
}

/// Show where the updater is. The version found stays for the steps that follow.
pub(in crate::ui::settings) fn show_update(window: &SettingsWindow, step: UpdateStep) {
    let page = window.global::<About>();
    page.set_update(match step {
        UpdateStep::Store => UpdateState::Store,
        UpdateStep::Checking => UpdateState::Checking,
        UpdateStep::Latest => UpdateState::Latest,
        UpdateStep::Available(version) => {
            page.set_update_version(version.into());
            UpdateState::Available
        }
        UpdateStep::Downloading(percent) => {
            page.set_update_percent(percent.into());
            UpdateState::Downloading
        }
        UpdateStep::Ready => UpdateState::Ready,
        UpdateStep::Failed(error) => {
            page.set_update_error(error.to_string().into());
            UpdateState::Failed
        }
    });
}
