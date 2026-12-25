//! "Funput": updates, links, the licences of what ships inside the app, and what is done
//! with files, in [`transfer`].

mod transfer;

use slint::ComponentHandle;

use crate::shared::commands::{self, UpdateStep};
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
    if packaged::is_packaged() {
        show_update(window, UpdateStep::Store);
    }

    transfer::wire(window);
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

#[cfg(test)]
mod tests {
    /// Microsoft Store updates its own build: the page may name it, never offer to.
    #[test]
    fn a_store_build_has_no_button() {
        let panel = include_str!("../../../../ui/pages/funput/update/panel.slint");
        let of = |state: &str| {
            let (_, branch) = panel
                .split_once(&format!("if state == UpdateState.{state} {{"))
                .expect("a face for the state");
            branch.split_once('}').expect("an end to it").0
        };
        assert!(of("available").contains("action: \"Cập nhật\""));
        assert!(of("store").contains("action: \"\""));
    }
}
