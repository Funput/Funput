//! The page Settings opens on, which its process is told by name.

use crate::Page;

/// The variable the name comes in.
pub(super) const PAGE_ENV: &str = "FUNPUT_SETTINGS_ACTIVE";

pub(super) fn name(page: Page) -> &'static str {
    match page {
        Page::Overview => "overview",
        Page::Vietnamese => "vietnamese",
        Page::English => "english",
        Page::Shortcuts => "shortcuts",
        Page::Funput => "funput",
    }
}

/// The page this process was told, or the first one.
pub(super) fn asked_for() -> Page {
    let name = std::env::var(PAGE_ENV).unwrap_or_default();
    named(&name).unwrap_or_default()
}

/// The page of a name, which may be from before the pages were divided as they are now.
fn named(name: &str) -> Option<Page> {
    Some(match name {
        "overview" | "general" | "apps" => Page::Overview,
        "vietnamese" | "typing" | "input" | "smart" => Page::Vietnamese,
        "english" | "keyboard" => Page::English,
        "shortcuts" => Page::Shortcuts,
        "funput" | "data" | "about" => Page::Funput,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_opens_by_its_name_and_by_the_ones_it_had() {
        for (page, old) in [
            (Page::Overview, &["general", "apps"][..]),
            (Page::Vietnamese, &["typing", "input", "smart"]),
            (Page::English, &["keyboard"]),
            (Page::Shortcuts, &[]),
            (Page::Funput, &["data", "about"]),
        ] {
            for name in old.iter().copied().chain([name(page)]) {
                assert_eq!(named(name), Some(page), "{name}");
            }
        }
        assert_eq!(named("nowhere"), None);
    }
}
