//! Fill the Settings window from the settings as they stand now.

use super::{callbacks, overview};
use crate::SettingsWindow;
use crate::shared::shell;

pub(super) fn populate(window: &SettingsWindow) {
    let settings = shell::snapshot();
    overview::show(window);
    callbacks::show_method(window, settings.method);
    callbacks::show_vietnamese(window, &settings);
    callbacks::show_english(window, &settings);
}
