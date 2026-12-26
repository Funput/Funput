//! What the look of a window needs from Windows: whether to move, a title bar in the
//! colour of the Funput look, and the backdrop of the windows that are not in it yet.

mod caption;
pub(crate) mod mica;
mod motion;

pub(crate) use caption::tint as tint_caption;
pub(crate) use motion::wanted as motion;
