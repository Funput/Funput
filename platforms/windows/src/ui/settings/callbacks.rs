//! Wires every page to the settings, and shows them there. "Tổng quan" and "Gõ tắt" have
//! modules of their own beside this one; the other pages are in here, one each, with
//! what more than one page does.

use slint::ComponentHandle;

use crate::ui::models;
use crate::{Overview, SettingsWindow, Typing};
use funput_config::Method;

use super::{overview, shortcuts};

mod composer;
mod english;
mod funput;
mod transfer;
mod vietnamese;

pub(super) use composer::start_over;
pub(super) use english::show as show_english;
pub(super) use funput::show_update;
pub(super) use vietnamese::show as show_vietnamese;

/// Show the typing method everywhere the window has it: picked on "Tổng quan", and in the
/// examples of the pages beside it.
pub(super) fn show_method(window: &SettingsWindow, method: Method) {
    window
        .global::<Overview>()
        .set_method(models::method_index(method));
    let typing = window.global::<Typing>();
    typing.set_method(models::typing_method(method));
    typing.set_name(models::method_name(method).into());
}

pub(super) fn wire(window: &SettingsWindow) {
    overview::wire(window);
    vietnamese::wire(window);
    english::wire(window);
    shortcuts::wire(window);
    funput::wire(window);
    transfer::wire(window);
    composer::wire(window);
}
