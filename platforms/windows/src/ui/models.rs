//! Adapters from persisted Rust data to Slint models.

use slint::{ModelRc, SharedString, VecModel};

use crate::TypingMethod;
use funput_config::{Method, Settings};

/// The typing methods in the order the sliders show them.
pub(super) const METHODS: [Method; 3] = [Method::Telex, Method::TelexAdvanced, Method::Vni];

/// [`METHODS`] by the names a slider has room for.
pub(super) fn methods() -> ModelRc<SharedString> {
    let names = METHODS.map(|method| method_name(method).into());
    ModelRc::new(VecModel::from_iter(names))
}

/// The place of `method` in [`METHODS`], as Slint counts.
pub(super) fn method_index(method: Method) -> i32 {
    METHODS.iter().position(|m| *m == method).unwrap_or(0) as i32
}

pub(super) fn typing_method(method: Method) -> TypingMethod {
    match method {
        Method::Telex => TypingMethod::Telex,
        Method::TelexAdvanced => TypingMethod::TelexPlus,
        Method::Vni => TypingMethod::Vni,
    }
}

/// A new method does not compile until it is named here; it belongs in [`METHODS`] too.
pub(super) fn method_name(method: Method) -> &'static str {
    match method {
        Method::Telex => "Telex",
        Method::TelexAdvanced => "Telex+",
        Method::Vni => "VNI",
    }
}

/// What is typed, a cap for each letter as the keyboard shows it.
pub(super) fn letter_caps(typed: &str) -> ModelRc<SharedString> {
    let caps: Vec<String> = typed.to_uppercase().chars().map(String::from).collect();
    keycaps(&caps)
}

/// A key combination, a cap for each key.
pub(super) fn keycaps(caps: &[String]) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from_iter(caps.iter().map(SharedString::from)))
}

/// The keys that switch between English and Vietnamese, as they are set.
pub(super) fn toggle_caps(settings: &Settings) -> Vec<String> {
    match &settings.toggle_combo {
        Some(combo) => combo.caps(),
        None => settings
            .toggle_hotkey
            .caps()
            .iter()
            .map(ToString::to_string)
            .collect(),
    }
}
