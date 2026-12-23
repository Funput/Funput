//! Tray Control Center flyout (short-lived Slint child process).

mod exit;
mod placement;
mod quick;
mod wire;

use std::cell::Cell;

use slint::winit_030::{EventResult, WinitWindowAccessor};
use slint::{ComponentHandle, ModelRc, PhysicalPosition, VecModel, Weak};

use crate::shared::shell;
use crate::ui::quick::{Choice, Key};
use crate::ui::{common, mica};
use crate::{ControlCenterWindow, Look, Theme};
use funput_config::Method;
use quick::{CHOICES, KEYS};

pub(super) use exit::{DISMISS as EXIT_DISMISS, tab as exit_tab};

/// The typing methods in the order the slider shows them.
const METHODS: [Method; 3] = [Method::Telex, Method::TelexAdvanced, Method::Vni];

/// Build, show, and wire the flyout. Returns the exit code after the event loop.
pub(super) fn open() -> u8 {
    let window = ControlCenterWindow::new().expect("create control center");
    populate(&window);
    wire::attach(&window);
    let _ = window.show();
    position_above_tray(window.window());
    schedule_backdrop(window.as_weak());
    common::set_icon(&window);
    watch_focus_loss(window.as_weak());
    let _vi_en = common::follow_vi_en(&window, wire::show_vi_en);
    let _ = slint::run_event_loop();
    exit::code()
}

fn populate(window: &ControlCenterWindow) {
    let s = shell::snapshot();
    window.global::<Look>().set_motion(common::look::motion());
    window.set_vietnamese(shell::enabled());
    let names = METHODS.map(|method| method_name(method).into());
    window.set_methods(ModelRc::new(VecModel::from_iter(names)));
    let method = METHODS.iter().position(|method| *method == s.method);
    window.set_method(method.unwrap_or(0) as i32);
    window.set_keys(Key::show(KEYS));
    window.set_choices(Choice::show(CHOICES));
    window.set_hotkey_label(hotkey_label(&s).into());
    window.set_room(placement::room(tray()) as f32);
}

fn schedule_backdrop(weak: Weak<ControlCenterWindow>) {
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(window) = weak.upgrade() {
            let active = mica::apply_flyout(window.window());
            window.global::<Theme>().set_mica(active);
        }
    });
}

fn watch_focus_loss(weak: Weak<ControlCenterWindow>) {
    // Arm after the first event-loop turn so show() does not dismiss immediately.
    let armed = Cell::new(false);
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(window) = weak.upgrade() {
            armed.set(true);
            window.window().on_winit_window_event(move |_, event| {
                use slint::winit_030::winit::event::WindowEvent;
                if let WindowEvent::Focused(false) = event
                    && armed.get()
                {
                    exit::dismiss();
                }
                EventResult::Propagate
            });
        }
    });
}

/// The tray icon, which the parent passes in the environment.
fn tray() -> placement::Rect {
    placement::Rect::from_size(
        env_f64("FUNPUT_TRAY_X"),
        env_f64("FUNPUT_TRAY_Y"),
        env_f64("FUNPUT_TRAY_W").max(1.0),
        env_f64("FUNPUT_TRAY_H"),
    )
}

fn position_above_tray(window: &slint::Window) {
    let size = window.size().to_logical(window.scale_factor());
    let (x, y) = placement::place(tray(), f64::from(size.width), f64::from(size.height));
    window.set_position(PhysicalPosition::new(x, y));
}

fn env_f64(key: &str) -> f64 {
    std::env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.0)
}

/// By the names the slider has room for. A new method does not compile until it is
/// named here; it belongs in [`METHODS`] too.
fn method_name(method: Method) -> &'static str {
    match method {
        Method::Telex => "Telex",
        Method::TelexAdvanced => "Telex+",
        Method::Vni => "VNI",
    }
}

fn hotkey_label(s: &funput_config::Settings) -> String {
    if let Some(combo) = &s.toggle_combo {
        combo.caps().join("+")
    } else {
        s.toggle_hotkey.caps().join("+")
    }
}
