//! What more than one Funput window needs: open in the middle of the screen, show
//! its icon at the size Windows wants, and keep a VI/EN switch in step with the hook
//! process while it is open.

mod follow;
mod icon;
pub(crate) mod look;
mod place;

pub(crate) use follow::follow_vi_en;
pub(crate) use icon::{follow_monitor, set_icon, set_icon_per_monitor};
pub(crate) use place::{center_on_open, shrink_to_fit};
