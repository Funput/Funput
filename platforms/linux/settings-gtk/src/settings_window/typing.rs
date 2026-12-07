//! "Cách gõ" page: how keys become Vietnamese.
//! Each group lives in `typing/` so a later option is one file plus one `page.add`.

mod brackets;
mod extra_onsets;
mod method;
mod smart;

use adw::PreferencesPage;
use adw::prelude::*;

use crate::settings::Settings;

pub(super) fn page() -> PreferencesPage {
    let settings = Settings::load();
    let page = PreferencesPage::builder()
        .title("Cách gõ")
        .icon_name("input-keyboard-symbolic")
        .build();
    // Built first so the method radios can tell them which method is chosen: the
    // extra onsets' Telex nâng cao note and the bracket switch depend on it. The switch
    // sits right under the radios and the onsets last, as on Windows.
    let onsets = extra_onsets::Section::new(&settings);
    let brackets = brackets::Section::new(&settings);
    let (onsets_hear, brackets_hear) = (onsets.method_listener(), brackets.method_listener());
    page.add(&method::group(&settings, move |method| {
        onsets_hear(method);
        brackets_hear(method);
    }));
    page.add(brackets.group());
    page.add(&smart::group(&settings));
    page.add(onsets.group());
    brackets.follow(&page);
    page
}
