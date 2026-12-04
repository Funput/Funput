use crate::orthography::glide::{self, Glide};
use crate::unicode::marks::{Tone, apply_tone_to_vowel, tone_on_vowel, vowel_stem};
use crate::unicode::shapes::{VowelShape, apply_shape_to_vowel, base_vowel};

use super::pair::{circumflexed_uo_pair, horned_uo_pair, uo_pair_in_vowel_cluster};

fn horn(ch: char, tone: Option<Tone>) -> Option<char> {
    reshape(ch, VowelShape::Horn, tone)
}

/// `ch` re-shaped from its base letter, carrying `tone` instead of its own.
fn reshape(ch: char, shape: VowelShape, tone: Option<Tone>) -> Option<char> {
    let shaped = apply_shape_to_vowel(ch, shape)?;
    Some(match tone {
        Some(tone) => apply_tone_to_vowel(shaped, tone).unwrap_or(shaped),
        None => shaped,
    })
}

/// The `uo`-pair rewrite a shape key performs, ahead of single-vowel shaping:
/// móc completes or switches the pair to `ươ`, mũ switches `ươ` back to `uô`.
pub(crate) fn reshape_pair(buffer: &str, shape: VowelShape) -> Option<String> {
    match shape {
        VowelShape::Horn => apply_uo_compound(buffer),
        VowelShape::Circumflex => circumflex_uo(buffer),
        VowelShape::Breve => None,
    }
}

/// Turn an adjacent `ươ` into `uô` (`rưỡi` → `ruỗi`, `mươn` → `muôn`).
///
/// A mũ key only reaches the `ơ` on its own, which would leave the misspelled
/// `ưô`; the pair switches as a unit. The tone, whichever vowel carried it,
/// lands on the `ô` — the tonal nucleus of `uô`.
pub(crate) fn circumflex_uo(buffer: &str) -> Option<String> {
    let (u_index, o_index) = horned_uo_pair(buffer)?;
    let tone = buffer.chars().skip(u_index).take(2).find_map(tone_on_vowel);
    buffer
        .chars()
        .enumerate()
        .map(|(index, ch)| {
            if index == u_index {
                base_vowel(ch)
            } else if index == o_index {
                reshape(ch, VowelShape::Circumflex, tone)
            } else {
                Some(ch)
            }
        })
        .collect()
}

/// Horn an adjacent `uo` or `uô` into `ươ`; a word-final pair and the `u` of
/// `qu` horn only the `o` (see [`compound_target`]).
pub(crate) fn apply_uo_compound(buffer: &str) -> Option<String> {
    let (u_index, o_index, horn_u) = compound_target(buffer)?;
    let u = buffer.chars().nth(u_index)?;
    let o = buffer.chars().nth(o_index)?;
    let tone = tone_on_vowel(u).or_else(|| tone_on_vowel(o));
    let mut output = String::with_capacity(buffer.len() + 2);
    for (index, ch) in buffer.chars().enumerate() {
        output.push(if index == o_index {
            horn(ch, tone)?
        } else if index == u_index && horn_u {
            horn(ch, None)?
        } else if index == u_index && tone_on_vowel(ch).is_some() {
            vowel_stem(ch)?
        } else {
            ch
        });
    }
    Some(output)
}

pub(crate) fn apply_uo_compound_in_place(text: &mut String) -> bool {
    let buffer = text.as_str();
    let Some((u_index, o_index, horn_u)) = compound_target(buffer) else {
        return false;
    };

    let Some((u_offset, u)) = buffer.char_indices().nth(u_index) else {
        return false;
    };
    let Some((o_offset, o)) = buffer.char_indices().nth(o_index) else {
        return false;
    };
    let tone = tone_on_vowel(u).or_else(|| tone_on_vowel(o));
    let Some(horned_o) = horn(o, tone) else {
        return false;
    };
    text.replace_range(
        o_offset..o_offset + o.len_utf8(),
        horned_o.encode_utf8(&mut [0; 4]),
    );
    if horn_u || tone_on_vowel(u).is_some() {
        let Some(horned_u) = (if horn_u { horn(u, None) } else { vowel_stem(u) }) else {
            return false;
        };
        text.replace_range(
            u_offset..u_offset + u.len_utf8(),
            horned_u.encode_utf8(&mut [0; 4]),
        );
    }
    true
}

fn compound_target(buffer: &str) -> Option<(usize, usize, bool)> {
    // An unshaped pair, or `uô` when the móc replaces a mũ already typed
    // (`ruỗi` + móc → `rưỡi`).
    let (u_index, o_index) =
        uo_pair_in_vowel_cluster(buffer).or_else(|| circumflexed_uo_pair(buffer))?;
    let continued = o_index + 1 < buffer.chars().count();
    // The `u` of `qu` is onset, not part of a `ươ` compound — only the `o` horns
    // (`quở`, `quơ`), never the glide.
    let u_offset = buffer
        .char_indices()
        .nth(u_index)
        .map_or(buffer.len(), |(offset, _)| offset);
    let qu_glide = glide::at(buffer, u_offset) == Some(Glide::Qu);
    Some((u_index, o_index, continued && !qu_glide))
}
