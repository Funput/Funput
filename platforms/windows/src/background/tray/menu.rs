//! Native tray context-menu construction (right-click IA).

use tray_icon::menu::{Menu, MenuItem, PredefinedMenuItem};

pub(super) const SETTINGS_ID: &str = "settings";
pub(super) const CONVERT_ID: &str = "convert";
pub(super) const UPDATE_ID: &str = "check-update";
pub(super) const RESTART_ID: &str = "restart";
pub(super) const QUIT_ID: &str = "quit";

/// Phase B thin menu: Settings / Convert / Update / Restart / Quit (VI + methods live
/// in the flyout). Store builds omit Update — Microsoft owns that channel.
pub(super) fn build() -> Menu {
    let settings = MenuItem::with_id(SETTINGS_ID, "Cài đặt…", true, None);
    let convert = MenuItem::with_id(CONVERT_ID, "Chuyển mã…", true, None);
    let restart = MenuItem::with_id(RESTART_ID, "Khởi động lại bộ gõ", true, None);
    let quit = MenuItem::with_id(QUIT_ID, "Thoát", true, None);
    let menu = Menu::new();
    if crate::shared::packaged::is_packaged() {
        menu.append_items(&[
            &settings,
            &convert,
            &PredefinedMenuItem::separator(),
            &restart,
            &quit,
        ])
    } else {
        let update = MenuItem::with_id(UPDATE_ID, "Kiểm tra cập nhật…", true, None);
        menu.append_items(&[
            &settings,
            &convert,
            &update,
            &PredefinedMenuItem::separator(),
            &restart,
            &quit,
        ])
    }
    .expect("build tray menu");
    menu
}
