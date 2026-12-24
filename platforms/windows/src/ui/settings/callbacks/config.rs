//! The Dữ liệu page: export, import, and bringing a UniKey table over.
//!
//! The file pickers stay native (that is the one dialog Windows should own), but
//! results are reported through the window's own [`Notice`](../../../../ui/shell/notice.slint)
//! overlay rather than `rfd::MessageDialog`, a system message box that would look
//! nothing like this window.

mod message;

use slint::ComponentHandle;

use crate::shared::commands;
use crate::{DataActions, SettingsWindow};
use funput_config::transfer;

use message::{import_body, shown_path, unikey_body};

use super::super::{populate, shortcuts};

pub(super) fn wire(window: &SettingsWindow) {
    let page = window.global::<DataActions>();

    let weak = window.as_weak();
    page.on_export_config(move || {
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(format!("Funput-config-{}.json", transfer::today_stamp()))
            .add_filter("JSON", &["json"])
            .save_file()
        else {
            return;
        };
        let Some(window) = weak.upgrade() else {
            return;
        };
        shortcuts::settle(&window);
        match commands::export_config(&path) {
            Ok(()) => notice(&window, "Đã xuất cấu hình", &shown_path(&path), false),
            Err(err) => notice(&window, "Không xuất được cấu hình", &err.to_string(), true),
        }
    });

    let weak = window.as_weak();
    page.on_import_config(move || {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("JSON", &["json"])
            .pick_file()
        else {
            return;
        };
        let Some(window) = weak.upgrade() else {
            return;
        };
        import(
            &window,
            move || commands::import_config(&path),
            |window, result| match result {
                Ok(summary) => notice(window, "Đã nhập cấu hình", &import_body(&summary), false),
                Err(err) => notice(window, "Không nhập được cấu hình", &err.to_string(), true),
            },
        );
    });

    // Opening the tool closes this window: one UI child at a time, which is the rule
    // Settings and the flyout already follow.
    page.on_open_convert(crate::ui::launch_convert);

    let weak = window.as_weak();
    page.on_import_unikey(move || {
        // UniKey writes `ukmacro.txt`, so `.txt` is the filter, but the file can
        // be named anything once the user has copied it somewhere, hence the
        // second, unrestricted entry.
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("ukmacro.txt")
            .add_filter("Bảng gõ tắt UniKey", &["txt"])
            .add_filter("Tất cả tệp", &["*"])
            .pick_file()
        else {
            return;
        };
        let Some(window) = weak.upgrade() else {
            return;
        };
        import(
            &window,
            move || commands::import_unikey_macros(&path),
            |window, result| match result {
                Ok((summary, charset)) => {
                    let body = unikey_body(&summary, charset);
                    notice(window, "Đã nhập từ UniKey", &body, false);
                }
                Err(err) => {
                    notice(
                        window,
                        "Không nhập được bảng gõ tắt",
                        &err.to_string(),
                        true,
                    );
                }
            },
        );
    });
}

/// Run `read`, which merges a file into the settings, off the thread that draws: a big
/// table takes a while. `tell` reports what came of it.
fn import<T: Send + 'static>(
    window: &SettingsWindow,
    read: impl FnOnce() -> T + Send + 'static,
    tell: impl FnOnce(&SettingsWindow, T) + Send + 'static,
) {
    let before = shortcuts::importing(window);
    let weak = window.as_weak();
    std::thread::spawn(move || {
        let result = read();
        let _ = weak.upgrade_in_event_loop(move |window| {
            populate(&window);
            shortcuts::imported(&window, before);
            tell(&window, result);
        });
    });
}

/// Raise the in-window notice. `danger` is for a failure the user has to read, not
/// a summary they can wave away.
pub(in crate::ui::settings) fn notice(
    window: &SettingsWindow,
    title: &str,
    body: &str,
    danger: bool,
) {
    window.set_notice_title(title.into());
    window.set_notice_body(body.into());
    window.set_notice_danger(danger);
    window.set_notice_open(true);
}
