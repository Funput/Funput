//! `uo`, `uơ`, and `ưo` horn-compound normalization.

mod apply;
mod continuation;
mod pair;
mod revert;

pub(crate) use apply::{apply_uo_compound_in_place, circumflex_uo, reshape_pair};
pub(crate) use continuation::{
    complete_uo_horn_for_continuation, drop_stray_u_after_horn_u, normalize_horned_uo_open,
};
pub(crate) use pair::{ends_with_open_uo_horn, half_horned_uo_pair, uo_pair_in_vowel_cluster};
pub(crate) use revert::try_revert_uo_compound;

#[cfg(test)]
mod tests;
