use crate::unicode::shapes::strip_shape;

use super::pair::horned_uo_pair;

/// Take the horn off both halves of `ươ` when the horn key comes again, wherever
/// the pair sits in the vowel cluster: `ươ` → `uo`, `dươc` → `duoc`, `ngươi` →
/// `nguoi`. Stripping one half alone would leave `dưoc`. A tone stays where it is.
pub(crate) fn try_revert_uo_compound(buffer: &str) -> Option<String> {
    let (u_index, o_index) = horned_uo_pair(buffer)?;
    let mut output = String::with_capacity(buffer.len());
    for (index, ch) in buffer.chars().enumerate() {
        output.push(if index == u_index || index == o_index {
            strip_shape(ch)?
        } else {
            ch
        });
    }
    Some(output)
}
