//! The welcome window of the first run: three steps over a bay, drawn in
//! `ui/onboarding/`. This file opens it, fills it and wires it.
//!
//! - [`samples`]: what each typing method shows of itself.
//! - [`practice`]: the word to try.

mod practice;
mod samples;

use std::cell::RefCell;

use funput_config::Method;
use slint::{ComponentHandle, ModelRc, VecModel, Weak};

use crate::shared::{commands, shell};
use crate::ui::common;
use crate::ui::models::{self, METHODS};
use crate::{Look, OnboardingWindow, Welcome};
use practice::Practice;

thread_local! {
    static WINDOW: RefCell<Option<Weak<OnboardingWindow>>> = const { RefCell::new(None) };
    /// Started at the first key.
    static PRACTICE: RefCell<Option<Practice>> = const { RefCell::new(None) };
}

pub(super) fn open() {
    if let Some(window) = WINDOW.with(|cell| cell.borrow().as_ref().and_then(Weak::upgrade)) {
        window.global::<Welcome>().set_step(0);
        let _ = window.show();
        return;
    }

    let window = OnboardingWindow::new().expect("create onboarding window");
    let size = (window.get_open_width(), window.get_open_height());
    window.set_scale(common::shrink_to_fit(size));
    window.global::<Look>().set_motion(common::look::motion());
    fill(&window);
    wire(&window);
    let _ = window.show();
    common::look::tint_caption(&window);
    common::center_on_open(&window);
    common::set_icon_per_monitor(&window);
    WINDOW.with(|cell| *cell.borrow_mut() = Some(window.as_weak()));
}

fn fill(window: &OnboardingWindow) {
    let settings = shell::snapshot();
    let page = window.global::<Welcome>();
    page.set_methods(samples::options());
    page.set_toggle_keys(models::keycaps(&models::toggle_caps(&settings)));
    page.set_launch_at_login(settings.launch_at_login);
    show_method(window, settings.method);
}

/// Every picture of typing follows it. The word to try starts over: its keys are others.
fn show_method(window: &OnboardingWindow, method: Method) {
    let page = window.global::<Welcome>();
    page.set_method(models::method_index(method));
    page.set_greeting(ModelRc::new(VecModel::from(samples::greeting(method))));
    page.set_greeting_keys(samples::greeting_keys(method));
    page.set_sample_keys(samples::water_keys(method));
    page.set_trial_keys(samples::typed_keys(samples::samples(method).word, |_| {
        false
    }));
    page.set_trial("".into());
    page.set_trial_done(false);
    PRACTICE.set(None);
}

fn wire(window: &OnboardingWindow) {
    let page = window.global::<Welcome>();
    let weak = window.as_weak();
    page.on_pick_method(move |index| {
        if let (Some(window), Some(method)) = (weak.upgrade(), METHODS.get(index as usize)) {
            commands::set_method(*method);
            show_method(&window, *method);
        }
    });
    let weak = window.as_weak();
    page.on_try_key(move |text| {
        if let Some(window) = weak.upgrade() {
            try_key(&window, &text);
        }
    });
    // There is no notice here: the switch staying where it was is the signal, and
    // Settings explains it if the user tries again there.
    let weak = window.as_weak();
    page.on_set_launch(move |on| {
        let effective = commands::set_launch_at_login(on);
        if let Some(window) = weak.upgrade() {
            window.global::<Welcome>().set_launch_at_login(effective);
        }
    });
    let weak = window.as_weak();
    page.on_finish(move || {
        commands::complete_onboarding();
        if let Some(window) = weak.upgrade() {
            let _ = window.hide();
        }
    });
}

fn try_key(window: &OnboardingWindow, text: &str) {
    PRACTICE.with_borrow_mut(|practice| {
        let practice = practice.get_or_insert_with(|| Practice::new(shell::snapshot()));
        practice.press(text);
        let page = window.global::<Welcome>();
        let followed = practice.followed();
        page.set_trial(practice.text().into());
        page.set_trial_done(practice.done());
        page.set_trial_keys(samples::typed_keys(practice.asked, |i| i < followed));
    });
}
