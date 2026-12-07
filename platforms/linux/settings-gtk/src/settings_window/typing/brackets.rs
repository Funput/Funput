//! "Telex nâng cao": the switch that lets `[` type ơ and `]` type ư. Shown only while
//! that method is chosen, since no other method reads the keys as vowels; off, the
//! addon treats both as punctuation that ends the word. Windows' twin is
//! `platforms/windows/ui/pages/typing/bracket.slint`, macOS's `BracketVowelsSection`.

use adw::prelude::*;
use adw::{PreferencesGroup, PreferencesPage, SwitchRow};

use crate::settings::{Method, Settings};

pub(super) struct Section {
    group: PreferencesGroup,
    row: SwitchRow,
}

impl Section {
    pub(super) fn new(settings: &Settings) -> Self {
        let row = SwitchRow::builder()
            .title("Gõ [ ra ơ, ] ra ư")
            .subtitle("Tắt khi cần dấu ngoặc để viết code hay markdown. Gõ w đầu từ vẫn ra ư.")
            .active(settings.bracket_vowels)
            .build();
        row.connect_active_notify(|row| {
            let on = row.is_active();
            Settings::update(|settings| settings.bracket_vowels = on);
        });
        let group = PreferencesGroup::builder().title("Telex nâng cao").build();
        group.add(&row);
        group.set_visible(shows_for(settings.method));
        Self { group, row }
    }

    pub(super) fn group(&self) -> &PreferencesGroup {
        &self.group
    }

    /// For the method radios on this page: the group comes and goes with Telex nâng cao.
    pub(super) fn method_listener(&self) -> impl Fn(Method) + Clone + 'static {
        let group = self.group.downgrade();
        move |method| {
            if let Some(group) = group.upgrade() {
                group.set_visible(shows_for(method));
            }
        }
    }

    /// Re-read on every visit to `page`: onboarding can change the method elsewhere.
    /// Hooked on the page rather than the group, which is not mapped while hidden.
    pub(super) fn follow(&self, page: &PreferencesPage) {
        let (group, row) = (self.group.downgrade(), self.row.downgrade());
        page.connect_map(move |_| {
            let (Some(group), Some(row)) = (group.upgrade(), row.upgrade()) else {
                return;
            };
            let settings = Settings::load();
            group.set_visible(shows_for(settings.method));
            // Only on a change, so a visit never rewrites the file with what it holds.
            if row.is_active() != settings.bracket_vowels {
                row.set_active(settings.bracket_vowels);
            }
        });
    }
}

fn shows_for(method: Method) -> bool {
    method == Method::TelexAdvanced
}
