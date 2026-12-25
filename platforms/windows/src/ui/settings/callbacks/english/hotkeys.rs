//! What the menu of a shortcut offers, and which of it is in use.

use slint::{ModelRc, VecModel};

use crate::shared::commands;
use crate::ui::{models, recorder};
use crate::{HotkeyCaps, HotkeyPick};
use funput_config::{FlipHotkey, Hotkey, KeyCombo, NO_KEY, Settings};

/// A shortcut Funput comes with.
pub(super) trait Preset: Copy + PartialEq + 'static {
    /// In the order the menu shows them.
    const ALL: &'static [Self];
    fn caps(self) -> &'static [&'static str];
    /// The key it is on, as [`KeyCombo::vk`] has it.
    fn vk(self) -> u16;
    /// The one in use, or `None` while it is off. A recorded one is used over a preset.
    fn read(settings: &Settings) -> Option<Choice<Self>>;
    fn store(self);
    fn store_combo(combo: KeyCombo);
}

impl Preset for Hotkey {
    const ALL: &'static [Self] = &[Self::CtrlBacktick, Self::CtrlSpace, Self::AltShift];

    fn caps(self) -> &'static [&'static str] {
        self.caps()
    }
    fn vk(self) -> u16 {
        match self {
            Self::CtrlBacktick => 0xC0,
            Self::CtrlSpace => 0x20,
            Self::AltShift => NO_KEY,
        }
    }
    fn read(settings: &Settings) -> Option<Choice<Self>> {
        let own = settings.toggle_combo.clone().map(Choice::Own);
        own.or(Some(Choice::Preset(settings.toggle_hotkey)))
    }
    fn store(self) {
        commands::set_toggle_hotkey(self);
    }
    fn store_combo(combo: KeyCombo) {
        commands::set_toggle_combo(combo);
    }
}

impl Preset for FlipHotkey {
    const ALL: &'static [Self] = &[Self::CtrlShiftZ, Self::CtrlShiftX];

    fn caps(self) -> &'static [&'static str] {
        self.caps()
    }
    fn vk(self) -> u16 {
        match self {
            Self::Off => NO_KEY,
            Self::CtrlShiftZ => 0x5A,
            Self::CtrlShiftX => 0x58,
        }
    }
    fn read(settings: &Settings) -> Option<Choice<Self>> {
        let own = settings.flip_combo.clone().map(Choice::Own);
        let preset = Some(settings.flip_hotkey).filter(|preset| *preset != Self::Off);
        own.or(preset.map(Choice::Preset))
    }
    fn store(self) {
        commands::set_flip_hotkey(self);
    }
    fn store_combo(combo: KeyCombo) {
        commands::set_flip_combo(combo);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Choice<P> {
    Preset(P),
    /// Recorded by the user.
    Own(KeyCombo),
}

impl<P: Preset> Choice<P> {
    /// Recording the keys of a preset picks the preset, or the menu would have it twice.
    fn recorded(combo: KeyCombo) -> Self {
        let same = |preset: &&P| preset.vk() == combo.vk && combo.caps() == preset.caps();
        match P::ALL.iter().find(same) {
            Some(preset) => Self::Preset(*preset),
            None => Self::Own(combo),
        }
    }

    pub fn store(self) {
        match self {
            Self::Preset(preset) => preset.store(),
            Self::Own(combo) => P::store_combo(combo),
        }
    }

    fn caps(&self) -> HotkeyCaps {
        let caps = match self {
            Self::Preset(preset) => preset.caps().iter().map(|cap| cap.to_string()).collect(),
            Self::Own(combo) => combo.caps(),
        };
        HotkeyCaps {
            keys: models::keycaps(&caps),
            name: caps.join(" + ").into(),
        }
    }
}

/// Make what was just pressed the shortcut. `false` when it cannot be one.
pub(super) fn record<P: Preset>(key: &str, ctrl: bool, alt: bool, shift: bool, win: bool) -> bool {
    let recorded = recorder::record(key, ctrl, alt, shift, win);
    let done = recorded.is_some();
    if let Some(recorded) = recorded {
        Choice::<P>::recorded(recorded.combo).store();
    }
    done
}

/// A shortcut as this window has seen it. The settings forget a recorded one as soon as
/// another is picked, and the one in use when it is turned off; the menu and the switch
/// can still go back to them while the window is open.
pub(super) struct Shortcut<P> {
    current: Choice<P>,
    own: Option<KeyCombo>,
}

impl<P: Preset> Shortcut<P> {
    /// `first` is what turning it on gives when there is nothing to go back to.
    pub const fn new(first: P) -> Self {
        Self {
            current: Choice::Preset(first),
            own: None,
        }
    }

    pub fn current(&self) -> &Choice<P> {
        &self.current
    }

    /// Every line of the menu but the last, which records another.
    fn options(&self) -> impl Iterator<Item = Choice<P>> {
        let presets = P::ALL.iter().copied().map(Choice::Preset);
        presets.chain(self.own.clone().map(Choice::Own))
    }

    pub fn option(&self, index: usize) -> Option<Choice<P>> {
        self.options().nth(index)
    }

    pub fn show(&mut self, settings: &Settings) -> HotkeyPick {
        let now = P::read(settings);
        let on = now.is_some();
        if let Some(now) = now {
            if let Choice::Own(combo) = &now {
                self.own = Some(combo.clone());
            }
            self.current = now;
        }
        let options: Vec<_> = self.options().collect();
        let current = options.iter().position(|option| *option == self.current);
        let clash = matches!(&self.current, Choice::Own(own) if recorder::system_conflict(own));
        HotkeyPick {
            options: ModelRc::new(VecModel::from_iter(options.iter().map(Choice::caps))),
            current: current.unwrap_or(0) as i32,
            on,
            clash: on && clash,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use funput_desktop::ShellState;
    use slint::Model;

    /// [`Choice::store`], on a state of the test's own.
    fn store(state: &mut ShellState, choice: Choice<FlipHotkey>) {
        match choice {
            Choice::Preset(preset) => state.set_flip_hotkey(preset),
            Choice::Own(combo) => state.set_flip_combo(combo),
        }
    }

    fn combo(key: &str, win: bool) -> KeyCombo {
        recorder::record(key, true, false, true, win).unwrap().combo
    }

    fn names(pick: &HotkeyPick) -> Vec<String> {
        pick.options.iter().map(|o| o.name.to_string()).collect()
    }

    #[test]
    fn turning_it_off_and_on_gives_back_what_was_in_use() {
        for used in [
            Choice::Preset(FlipHotkey::CtrlShiftZ),
            Choice::Preset(FlipHotkey::CtrlShiftX),
            Choice::Own(combo("K", false)),
            Choice::Own(combo("", false)),
        ] {
            let mut state = ShellState::new(None);
            let mut flip = Shortcut::new(FlipHotkey::CtrlShiftZ);
            store(&mut state, used);
            let before = state.settings().clone();
            let shown = flip.show(&before);
            assert!(shown.on);

            state.set_flip_hotkey(FlipHotkey::Off);
            let off = flip.show(state.settings());
            assert!(!off.on);
            assert_eq!((off.current, names(&off)), (shown.current, names(&shown)));

            store(&mut state, flip.current().clone());
            let now = state.settings();
            assert_eq!(FlipHotkey::read(now), FlipHotkey::read(&before));
        }
    }

    #[test]
    fn with_nothing_to_go_back_to_it_starts_with_the_first() {
        let mut flip = Shortcut::new(FlipHotkey::CtrlShiftZ);
        let shown = flip.show(&Settings {
            flip_hotkey: FlipHotkey::Off,
            ..Settings::default()
        });
        assert!(!shown.on);
        assert_eq!(names(&shown), ["Ctrl + Shift + Z", "Ctrl + Shift + X"]);
        assert_eq!(*flip.current(), Choice::Preset(FlipHotkey::CtrlShiftZ));
    }

    #[test]
    fn a_recorded_one_stays_on_offer_after_a_preset_is_picked() {
        let mut toggle = Shortcut::new(Hotkey::CtrlBacktick);
        let own = combo("K", true);
        let mut settings = Settings {
            toggle_combo: Some(own.clone()),
            ..Settings::default()
        };
        let shown = toggle.show(&settings);
        assert_eq!((shown.current, shown.clash), (3, true));

        settings.toggle_combo = None;
        let shown = toggle.show(&settings);
        assert_eq!((shown.current, shown.clash), (0, false));
        assert_eq!(toggle.option(3), Some(Choice::Own(own)));
        assert_eq!(toggle.option(4), None);
    }

    #[test]
    fn recording_the_keys_of_a_preset_picks_it() {
        let recorded = |key, ctrl, alt, shift| {
            Choice::recorded(
                recorder::record(key, ctrl, alt, shift, false)
                    .unwrap()
                    .combo,
            )
        };
        assert_eq!(
            recorded(" ", true, false, false),
            Choice::Preset(Hotkey::CtrlSpace)
        );
        assert_eq!(
            recorded("", false, true, true),
            Choice::Preset(Hotkey::AltShift)
        );
        assert!(matches!(
            recorded("", true, false, true),
            Choice::<Hotkey>::Own(_)
        ));
    }
}
