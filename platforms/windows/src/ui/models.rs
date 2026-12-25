//! Adapters from persisted Rust data to Slint models.

use slint::{ModelRc, SharedString, VecModel};

use crate::TypingMethod;
use funput_config::{FlipHotkey, Hotkey, KeyCombo, Method};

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

pub(super) fn caps(hotkey: Hotkey) -> ModelRc<SharedString> {
    keycaps(hotkey.caps())
}

pub(super) fn flip_caps(hotkey: FlipHotkey) -> ModelRc<SharedString> {
    keycaps(hotkey.caps())
}

pub(super) fn combo_caps(combo: &KeyCombo) -> ModelRc<SharedString> {
    let rows: Vec<SharedString> = combo.caps().iter().map(|c| c.as_str().into()).collect();
    ModelRc::new(VecModel::from(rows))
}

fn keycaps(caps: &[&'static str]) -> ModelRc<SharedString> {
    let rows: Vec<SharedString> = caps.iter().map(|c| (*c).into()).collect();
    ModelRc::new(VecModel::from(rows))
}
