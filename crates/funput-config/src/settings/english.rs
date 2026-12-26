//! What becomes of an English word typed with Vietnamese on, as one choice of four.
//!
//! Three settings decide it, and most of their combinations differ in nothing anyone
//! would notice. A shell that shows them as one choice reads and writes them here.

use super::Settings;

/// From leaving every word to the tone keys, to keeping them all out of English words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnglishLevel {
    /// Any word takes tones: `coffee` comes out as `cofê`.
    AlwaysAccented,
    /// Only what can be a Vietnamese syllable does: `cofee`.
    ValidOnly,
    /// A word that is not Vietnamese gets its letters back once it is finished.
    FixedAfterWord,
    /// The same as soon as it cannot be Vietnamese any more. What a new install does.
    FixedAtOnce,
}

impl EnglishLevel {
    pub const ALL: [Self; 4] = [
        Self::AlwaysAccented,
        Self::ValidOnly,
        Self::FixedAfterWord,
        Self::FixedAtOnce,
    ];

    /// The one nearest to how `settings` stand. Restoring outweighs the spelling check,
    /// which then only changes what shows while the word is being typed.
    pub fn of(settings: &Settings) -> Self {
        match settings {
            s if s.smart_restore && s.eager_restore => Self::FixedAtOnce,
            s if s.smart_restore => Self::FixedAfterWord,
            s if s.spell_check => Self::ValidOnly,
            _ => Self::AlwaysAccented,
        }
    }

    /// A level that restores nothing leaves alone how soon it would: whoever turns
    /// restoring back on by itself gets it as it was.
    pub fn apply(self, settings: &mut Settings) {
        settings.spell_check = self == Self::ValidOnly;
        settings.smart_restore = matches!(self, Self::FixedAfterWord | Self::FixedAtOnce);
        if settings.smart_restore {
            settings.eager_restore = self == Self::FixedAtOnce;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_level_reads_back_as_itself() {
        for level in EnglishLevel::ALL {
            let mut settings = Settings::default();
            level.apply(&mut settings);
            assert_eq!(EnglishLevel::of(&settings), level);
        }
    }

    #[test]
    fn restoring_turned_back_on_alone_is_as_soon_as_it_was() {
        for before in [EnglishLevel::FixedAfterWord, EnglishLevel::FixedAtOnce] {
            for without in [EnglishLevel::AlwaysAccented, EnglishLevel::ValidOnly] {
                let mut settings = Settings::default();
                before.apply(&mut settings);
                without.apply(&mut settings);
                assert_eq!(EnglishLevel::of(&settings), without);
                settings.smart_restore = true;
                assert_eq!(EnglishLevel::of(&settings), before);
            }
        }
    }

    #[test]
    fn a_new_install_is_at_the_last_level_and_picking_it_changes_nothing() {
        let mut settings = Settings::default();
        assert_eq!(EnglishLevel::of(&settings), EnglishLevel::FixedAtOnce);
        EnglishLevel::FixedAtOnce.apply(&mut settings);
        assert_eq!(settings, Settings::default());
    }

    #[test]
    fn combinations_no_level_writes_still_read_as_one() {
        let with = |spell_check, smart_restore, eager_restore| Settings {
            spell_check,
            smart_restore,
            eager_restore,
            ..Settings::default()
        };
        assert_eq!(
            EnglishLevel::of(&with(true, true, true)),
            EnglishLevel::FixedAtOnce
        );
        // Restoring at once is a way of restoring: alone it does nothing.
        assert_eq!(
            EnglishLevel::of(&with(false, false, true)),
            EnglishLevel::AlwaysAccented
        );
    }
}
