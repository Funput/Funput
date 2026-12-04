use super::apply::apply_uo_compound;
use super::*;

#[test]
fn pair_accepts_tone_but_not_shape() {
    assert_eq!(uo_pair_in_vowel_cluster("truòng"), Some((2, 3)));
    assert_eq!(uo_pair_in_vowel_cluster("trưòng"), None);
    // A shaped pair is not a plain one: Telex `w` classification relies on it.
    assert_eq!(uo_pair_in_vowel_cluster("ruỗi"), None);
    assert_eq!(uo_pair_in_vowel_cluster("rưỡi"), None);
}

#[test]
fn shaped_pair_matchers_need_the_whole_pair() {
    assert_eq!(pair::circumflexed_uo_pair("ruỗi"), Some((1, 2)));
    assert_eq!(pair::circumflexed_uo_pair("thuông"), Some((2, 3)));
    assert_eq!(pair::circumflexed_uo_pair("ruoi"), None);
    assert_eq!(pair::circumflexed_uo_pair("rươi"), None);
    assert_eq!(pair::circumflexed_uo_pair("trưòng"), None);
    assert_eq!(pair::circumflexed_uo_pair("tôi"), None);

    assert_eq!(pair::horned_uo_pair("rưỡi"), Some((1, 2)));
    assert_eq!(pair::horned_uo_pair("THƯƠNG"), Some((2, 3)));
    assert_eq!(pair::horned_uo_pair("trưòng"), None);
    assert_eq!(pair::horned_uo_pair("thuở"), None);
    assert_eq!(pair::horned_uo_pair("ruỗi"), None);
}

#[test]
fn horn_replaces_the_circumflex_of_a_uo_pair() {
    assert_eq!(apply_uo_compound("ruỗi").as_deref(), Some("rưỡi"));
    assert_eq!(apply_uo_compound("muôn").as_deref(), Some("mươn"));
    assert_eq!(apply_uo_compound("RUÔNG").as_deref(), Some("RƯƠNG"));
    // A word-final pair and the `u` of `qu` horn only the `o`.
    assert_eq!(apply_uo_compound("ruô").as_deref(), Some("ruơ"));
    assert_eq!(apply_uo_compound("quô").as_deref(), Some("quơ"));
    assert_eq!(apply_uo_compound("quốc").as_deref(), Some("quớc"));

    let mut text = String::from("ruỗi");
    assert!(apply_uo_compound_in_place(&mut text));
    assert_eq!(text, "rưỡi");
}

#[test]
fn circumflex_replaces_the_horns_of_a_uo_pair() {
    assert_eq!(circumflex_uo("rười").as_deref(), Some("ruồi"));
    assert_eq!(circumflex_uo("mươn").as_deref(), Some("muôn"));
    assert_eq!(circumflex_uo("THƯỞNG").as_deref(), Some("THUỔNG"));
    assert_eq!(circumflex_uo("rươ").as_deref(), Some("ruô"));
    // A tone stranded on the `ư` follows the pair onto the `ô`.
    assert_eq!(circumflex_uo("rừơi").as_deref(), Some("ruồi"));
    // Half-horned and already-circumflexed pairs are left to single-vowel shaping.
    assert_eq!(circumflex_uo("quới"), None);
    assert_eq!(circumflex_uo("thuở"), None);
    assert_eq!(circumflex_uo("trưòng"), None);
    assert_eq!(circumflex_uo("ruồi"), None);
}

#[test]
fn reshape_pair_dispatches_on_the_shape() {
    use crate::unicode::shapes::VowelShape;

    assert_eq!(
        reshape_pair("truòng", VowelShape::Horn).as_deref(),
        Some("trường")
    );
    assert_eq!(
        reshape_pair("rười", VowelShape::Circumflex).as_deref(),
        Some("ruồi")
    );
    assert_eq!(reshape_pair("ruoi", VowelShape::Circumflex), None);
    assert_eq!(reshape_pair("rươi", VowelShape::Breve), None);
}

#[test]
fn applies_and_preserves_tone() {
    assert_eq!(apply_uo_compound("truòng").as_deref(), Some("trường"));
    assert_eq!(apply_uo_compound("quói").as_deref(), Some("quới"));
}

#[test]
fn normalizes_both_intermediate_orders() {
    assert_eq!(
        complete_uo_horn_for_continuation("truơ", 'n').as_deref(),
        Some("trươn")
    );
    assert_eq!(
        continuation::complete_horned_uo_for_continuation("trưo", 'n').as_deref(),
        Some("trươn")
    );
    assert_eq!(normalize_horned_uo_open("thưo").as_deref(), Some("thuơ"));
}
