//! The open row: what its fields hold, and what there is to say about them.

mod check;
pub(super) mod trial;

use funput_config::Shortcut;
use slint::{ComponentHandle, ModelRc, SharedString, TimerMode, VecModel};

use super::{PAUSE, table, with};
use crate::shared::shell;
use crate::ui::settings::callbacks;
use crate::{EditorState, SettingsWindow, Shortcuts};
pub(super) use check::check;
use check::{Refusal, quote, size};

pub(super) fn read(window: &SettingsWindow) -> Shortcut {
    let page = window.global::<Shortcuts>();
    Shortcut {
        trigger: page.get_trigger().into(),
        expansion: page.get_content().into(),
    }
}

/// Open the row at `index`, or the new one.
pub(super) fn open(window: &SettingsWindow, index: Option<usize>) {
    let row = with(|page| {
        page.history.close_edit();
        page.open = index;
        match index {
            Some(index) => shell::with_shortcuts(|rows| rows[index].clone()),
            None => page.draft.clone(),
        }
    });
    let page = window.global::<Shortcuts>();
    page.set_open(index.map_or(-1, |index| index as i32));
    page.set_trigger(row.trigger.into());
    page.set_content(row.expansion.into());
    // Whatever field has the focus holds another text now.
    callbacks::start_over();
    trial::clear(window);
    judge(window, EditorState::Saved);
}

/// The user changed one of the fields.
pub(super) fn edited(window: &SettingsWindow) {
    trial::clear(window);
    let saveable = judge(window, EditorState::Saving);
    let weak = window.as_weak();
    with(|page| {
        if saveable && page.open.is_some() {
            page.pause.start(TimerMode::SingleShot, PAUSE, move || {
                if let Some(window) = weak.upgrade() {
                    table::save(&window);
                }
            });
        } else {
            page.pause.stop();
        }
    });
}

/// Show what there is to say about the fields as they are. `state` is how an existing
/// row stands when nothing keeps it from being saved, which is what this returns.
pub(super) fn judge(window: &SettingsWindow, state: EditorState) -> bool {
    let row = read(window);
    let open = with(|page| page.open);
    let verdict = shell::with_shortcuts(|rows| check(rows, open, &row));
    let saveable = verdict.is_ok();

    let page = window.global::<Shortcuts>();
    page.set_editor(match (open, saveable) {
        (None, true) => EditorState::DraftReady,
        (None, false) => EditorState::Draft,
        (Some(_), true) => state,
        (Some(_), false) => EditorState::Blocked,
    });
    let (note, twin) = match verdict {
        Ok(()) => (standing_note(open), None),
        Err(Refusal::Blank) => (String::new(), None),
        Err(Refusal::NeverFires(reason)) => (reason, None),
        Err(Refusal::Taken(twin)) => {
            let content = shell::with_shortcuts(|rows| quote(&rows[twin].expansion));
            (format!("{} đang là \"{content}\"", row.trigger), Some(twin))
        }
    };
    page.set_note(note.into());
    page.set_twin(twin.map_or(-1, |twin| twin as i32));
    page.set_size(size(&row.expansion).into());
    page.set_trigger_keys(keys(&row.trigger));
    saveable
}

/// What the list says about a row that is in the table.
fn standing_note(open: Option<usize>) -> String {
    let list = with(|page| page.list.clone());
    let note = open.map(|index| list.note(index)).unwrap_or_default();
    note.error.or(note.warning).unwrap_or_default()
}

fn keys(trigger: &str) -> ModelRc<SharedString> {
    let keys = trigger.chars().map(|c| c.to_string().into());
    ModelRc::new(VecModel::from_iter(keys))
}
