//! Quick settings: a key for each setting that is on or off, a slider for each that
//! picks one of several. Every window that has some declares them in tables of [`Key`]
//! and [`Choice`]; how they look, `ui/kit/keys/quick.slint`, is the same everywhere.

mod choice;
mod face;
mod key;

pub(super) use choice::{Choice, Choosable};
pub(super) use face::{Face, icon};
pub(super) use key::{Detail, Key};

use slint::{ModelRc, VecModel};

fn model<T: Clone + 'static>(rows: impl Iterator<Item = T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from_iter(rows))
}
