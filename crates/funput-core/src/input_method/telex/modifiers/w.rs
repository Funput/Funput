use crate::composition::uo_horn::{half_horned_uo_pair, uo_pair_in_vowel_cluster};
use crate::input_method::KeyAction;
use crate::orthography::glide::{self, Glide};
use crate::unicode::marks::{is_vowel, tone_on_vowel, vowel_stem};
use crate::unicode::shapes::{
    VowelShape, base_vowel, shape_on_vowel, shape_target_index, shaped_vowel_index,
};

use super::super::last_char;

fn plain(ch: char, stem: char) -> bool {
    vowel_stem(ch).is_some_and(|value| value.eq_ignore_ascii_case(&stem))
        && tone_on_vowel(ch).is_none()
        && shape_on_vowel(ch).is_none()
}

fn ends_with_ua_target(buffer: &str) -> bool {
    let mut rev = buffer.char_indices().rev();
    if !rev.next().is_some_and(|(_, ch)| plain(ch, 'a')) {
        return false;
    }
    let Some((u_offset, u)) = rev.next() else {
        return false;
    };
    let is_u = vowel_stem(u).is_some_and(|stem| matches!(stem, 'u' | 'U' | 'ư' | 'Ư'));
    // `qua` is onset + `a`: no `ua` pair for the horn to target.
    is_u && glide::at(buffer, u_offset) != Some(Glide::Qu)
}

pub(crate) fn classify(buffer: &str) -> Option<KeyAction> {
    if uo_pair_in_vowel_cluster(buffer).is_some() {
        return horn();
    }
    let last = last_char(buffer)?;
    if is_vowel(last) {
        if let Some(shape) = shape_on_vowel(last) {
            return match shape {
                // Same shape again: the revert (`aww` → `aw`), resolved downstream.
                VowelShape::Breve | VowelShape::Horn => Some(KeyAction::Shape(shape)),
                // A mũ switches to the trần/móc its base letter takes (`âw` → `ă`,
                // `ôw` → `ơ`); `ê` has neither, so the key stays a normal letter.
                VowelShape::Circumflex => w_shape_for(last),
            };
        }
        if plain(last, 'a') {
            return if ends_with_ua_target(buffer) {
                horn()
            } else {
                Some(KeyAction::Shape(VowelShape::Breve))
            };
        }
        if plain(last, 'o') || plain(last, 'u') {
            if plain(last, 'u') && ends_with_qu_glide(buffer) {
                return None;
            }
            return horn();
        }
    }
    if let Some(shape) = repeated_w_shape(buffer) {
        return Some(KeyAction::Shape(shape));
    }
    if shape_target_index(buffer, VowelShape::Breve).is_some() {
        return Some(KeyAction::Shape(VowelShape::Breve));
    }
    if shape_target_index(buffer, VowelShape::Horn).is_some() {
        return horn();
    }
    None
}

/// The trần or móc a `w` already put on the nucleus, read from behind the final
/// (`tăn`, `sơt`, `dươc`): the same key again is its revert (`tănw` → `tanw`), as
/// `aww` → `aw` is next to the vowel. Without this the key found no target and
/// went in as a letter (`tănw`), or horned another vowel (`khoăn` → `khơăn`).
///
/// A half-made `ươ` (`nưoc`) is the one exception: there the key finishes the pair.
fn repeated_w_shape(buffer: &str) -> Option<VowelShape> {
    if half_horned_uo_pair(buffer).is_some() {
        return None;
    }
    [VowelShape::Breve, VowelShape::Horn]
        .into_iter()
        .find(|&shape| shaped_vowel_index(buffer, shape).is_some())
}

fn ends_with_qu_glide(buffer: &str) -> bool {
    let Some((u_offset, _)) = buffer
        .char_indices()
        .next_back()
        .filter(|&(_, ch)| plain(ch, 'u'))
    else {
        return false;
    };
    glide::at(buffer, u_offset) == Some(Glide::Qu)
}

fn horn() -> Option<KeyAction> {
    Some(KeyAction::Shape(VowelShape::Horn))
}

/// The trần/móc that `vowel`'s base letter can take: `a` → ă, `o`/`u` → ơ/ư.
fn w_shape_for(vowel: char) -> Option<KeyAction> {
    match base_vowel(vowel)?.to_ascii_lowercase() {
        'a' => Some(KeyAction::Shape(VowelShape::Breve)),
        'o' | 'u' => horn(),
        _ => None,
    }
}
