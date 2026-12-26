//! What the Funput look needs from Windows: whether to move, and a title bar in its
//! own colour.

mod caption;
mod motion;

pub(crate) use caption::tint as tint_caption;
pub(crate) use motion::wanted as motion;
