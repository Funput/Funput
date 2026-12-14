//! Corpus-backed checks for spell-check ("Kiểm tra chính tả") completeness &
//! tightness.
//!
//! The valid-rhyme inventory in `validation::rhyme` was cross-checked against an
//! attested Vietnamese word corpus (Viet74K). These tests lock in both directions:
//! (a) **recall** — real syllables, including established loanwords and onomatopoeia,
//! are never rejected (else spell-check would wrongly block a real word); and
//! (b) **precision** — structurally-plausible non-syllables are rejected.
//!
//! The last section types the opt-in extra onsets (`zô`, `jờ`, `fải`, `wá`) through
//! the public [`apply_with`] in every method, with and without the option.

use funput_core::{
    ComposeOptions, ExtraOnsets, InputMethod, SyllableRules, ToneStyle, TransformKind,
    apply_checked, apply_with, is_complete_syllable,
};
use proptest::prelude::*;

/// Real Vietnamese syllables (incl. established loanwords / onomatopoeia). Each MUST
/// be accepted as a complete syllable — otherwise spell-check would block a real word.
const MUST_ACCEPT: &[&str] = &[
    // Everyday vocabulary across the rhyme space.
    "ăn",
    "uống",
    "người",
    "nghiêng",
    "được",
    "trường",
    "khỏe",
    "thúy",
    "quỳnh",
    "khuỷu",
    "hươu",
    "rượu",
    "khuya",
    "nghệ",
    "ngoại",
    "huỳnh",
    "quặng",
    "thoăn",
    "choắt",
    // The loanword / onomatopoeia rhymes added in Mức B (each previously blocked).
    "buýt",
    "huýt",
    "suýt",
    "quýt",
    "quỵt",
    "giêng",
    "giếng",
    "giềng",
    "yểng",
    "tuýp",
    "tuyn",
    "luyn",
    "xoong",
    "boong",
    "soóc",
    "moóc",
    "oăm",
    "khoằm",
    "huých",
    "uỵch",
    "khuều",
    "ngoao",
    "ngoém",
    "héc",
    "véc",
    // `gi` absorbs the `i` of `iêc` (cá giếc), and the interjection rhyme `ưm`.
    "giếc",
    "ừm",
    "hừm",
    "ngừm",
    // The open `uơ`, with every onset Viet74K gives it, and `qu` + `ơ` beside it.
    "thuở",
    "huơ",
    "khuơ",
    "khuờ",
    "uở",
    "quở",
];

/// Toned forms that are NOT valid Vietnamese but are structurally close enough to
/// slip past a naive check. Each MUST be rejected.
const MUST_REJECT: &[&str] = &[
    "tèt", // stop coda + huyền (a stop coda allows only sắc / nặng)
    "bèc", // stop coda + huyền
    "tẽt", // stop coda + ngã ("text")
    "eg", "id", "oab", "onk", "erf", "az", "ngb", // non-Vietnamese rhyme / structure
    // A consonant between onset and vowel, which an order-blind parse reads as
    // the coda (`cno` → rhyme `on`).
    "cno", "cna", "cnu", "tnó", "ctá", "ona",
    // The open `uơ` behind an onset no word gives it: what `ưo` + a tone leaves on
    // the way to `ường`, or English typed in Telex (`twos` → `tuớ`).
    "tuớ", "nuớ", "giuờ", "truờ", "luơ",
    // `êc` stands only for `iêc` after `gi`; no other onset takes it.
    "tếc", "bếc",
    // `ơng` is a place-name rhyme; elsewhere it is a stray `w` (`kwong` → `kơng`).
    "kơng", "tơng", "cơng", "ơng",
];

#[test]
fn corpus_real_syllables_accepted() {
    for &s in MUST_ACCEPT {
        assert!(
            is_complete_syllable(s),
            "real syllable wrongly rejected: {s}"
        );
    }
}

#[test]
fn corpus_nonsyllables_rejected() {
    for &s in MUST_REJECT {
        assert!(
            !is_complete_syllable(s),
            "non-syllable wrongly accepted: {s}"
        );
    }
}

/// Type a Telex sequence with the spell-check gate on.
fn type_checked(keys: &str) -> String {
    let mut buf = String::new();
    for k in keys.chars() {
        buf = apply_checked(&buf, k, InputMethod::Telex, ToneStyle::Traditional, true).text;
    }
    buf
}

/// End-to-end recall: typing a real word with spell-check ON must still compose it —
/// proof that the Mức B tightening never blocks a real word via the gate. (Sequences
/// chosen to avoid the `oo`→`ô` Telex digraph; those rhymes are covered above.)
#[test]
fn spell_check_keeps_real_words() {
    for (keys, expected) in [
        ("quyts", "quýt"),
        ("buyts", "buýt"),
        ("suyts", "suýt"),
        ("huychs", "huých"),
        ("gieengs", "giếng"),
        ("nghieeng", "nghiêng"),
        // "Hồng Kông" — k+ô loanword composes end-to-end with the gate on.
        ("hoongf", "hồng"),
        ("koong", "kông"),
        ("drawng", "drăng"), // cluster onset dr (Ea Drăng)
        // Tây Nguyên toponyms: final k ≈ c and cluster onsets.
        ("ddawks", "đắk"), // Đắk Lắk
        ("lawks", "lắk"),
        ("kroong", "krông"), // Krông Pắc
        ("pawcs", "pắc"),
        ("buks", "búk"),     // Krông Búk
        ("ploong", "plông"), // Kon Plông
    ] {
        assert_eq!(type_checked(keys), expected, "blocked real word: {keys}");
    }
}

/// Central Highlands (Tây Nguyên) toponyms with non-native structure: cluster
/// onsets (`kr`, `pl`, `dr`, `gl`) and the final `k` allophone of `c`. These must
/// be accepted so spell-check / auto-restore never destroys real place names.
#[test]
fn tay_nguyen_place_names_accepted() {
    for &s in &[
        "đắk",   // Đắk Lắk / Đắk Nông — final k ≈ c, sắc
        "lắk",   // Đắk Lắk
        "krông", // cluster onset kr (Krông Pa, Krông Nô)
        "drăng", // cluster onset dr (Ea Drăng)
        "glong", // cluster onset gl (Đắk Glong)
        "chư",   // Chư Pưh / Chư Sê
        "kông",  // k + ô — loanword/toponym (Hồng Kông, Kông Chro)
        "pơng",  // ơng rhyme (Chư Pơng, Pơng Drang)
        "lơng",  // Kông Lơng Khơng
        "khơng", // Kông Lơng Khơng
        "krơng", // Đắk Krơng
        "pắc",   // Krông Pắc
        "búk",   // Krông Búk — final k ≈ c
        "nông",  // Đắk Nông
        "plông", // Kon Plông
        "prông", // Chư Prông
        "grai",  // Ia Grai
        "kon",   // Kon Tum
        "tum", "pơ", // Đak Pơ
        // Clusters no English word begins with: any rhyme after them is a name's.
        "kpă",    // Kpă (open ă, which native Vietnamese never has)
        "kpăng",  // Kpăng
        "kdăm",   // Ia Kdăm
        "mrơn",   // Ia Mrơn
        "rcăm",   // Chư Rcăm
        "rsươm",  // Ia Rsươm
        "hrê",    // Hrê
        "xtiêng", // Xtiêng
        "dliê",   // Cư Dliê M'nông (open iê)
        "đrắk",   // M'Đrắk
    ] {
        assert!(
            is_complete_syllable(s),
            "Tây Nguyên name wrongly rejected: {s}"
        );
    }
}

/// Common loanword place names that also break native phonotactics.
#[test]
fn loanword_place_names_accepted() {
    // "Hồng Kông": both syllables must hold up (hồng is native; kông is k+ô).
    assert!(is_complete_syllable("hồng"));
    assert!(is_complete_syllable("kông"));
    // Kenya / Canada-style k+front already worked; keep as guard.
    assert!(is_complete_syllable("kê"));
}

/// Boundary of the chosen scope. The finals `h`, `l`, `r` (`Chư Păh`, `Ea Nuôl`,
/// `Blơr`) are never complete syllables: in Telex they are English `cash` (`s` +
/// `h`), `cool` and the hỏi key. VNI keeps them alive while typing (see
/// `is_definitely_invalid_in`) and its digits keep them at the word boundary;
/// Telex types them with the double key (`Blowrr`) or the flip hotkey.
#[test]
fn tay_nguyen_out_of_scope_still_rejected() {
    for s in ["blơr", "păh", "nuôl"] {
        assert!(!is_complete_syllable(s), "name final not in scope: {s}");
    }
    // Onsets English begins words with stay out too: `know` → `knơ`, `slow` → `slơ`.
    for s in ["knơ", "slơ"] {
        assert!(!is_complete_syllable(s), "English onset: {s}");
    }
    // A cluster shared with English takes only its names' rhymes: `green` → `grên`,
    // `plans` → `plán` are English, whatever the rhyme (#818).
    for s in ["grên", "blơ", "brơn", "prăn", "plán", "drâm", "plắk"] {
        assert!(
            !is_complete_syllable(s),
            "English through a shared cluster: {s}"
        );
    }
    // So does a final `k` outside the names that write it: `task`, `books`.
    for s in ["ták", "bốk", "dék", "ák"] {
        assert!(!is_complete_syllable(s), "English final k: {s}");
    }
}

/// Personal names written with the older `dz` for `d` (Dzũng, Hồ Dzếnh, Dzoãn).
/// `dz` spells a native sound, so it takes native rhymes only: the English words
/// that begin with it (`Dzungar`) are still no syllable.
#[test]
fn dz_names_accepted_with_native_rhymes_only() {
    for s in ["dzũng", "Dzếnh", "dzoãn", "DZUI", "dzậy"] {
        assert!(is_complete_syllable(s), "dz name wrongly rejected: {s}");
    }
    for s in ["dzungar", "dzr", "dză"] {
        assert!(!is_complete_syllable(s), "not a dz syllable: {s}");
    }
}

/// The k≈c allophone must NOT over-accept English: a lone trailing `k` only maps to
/// `c`, and the stop-coda tone rule still applies, so `book`/`look` (no sắc/nặng)
/// and `rock` (coda `ck`) stay rejected.
#[test]
fn final_k_does_not_overaccept_english() {
    for &s in &["book", "look", "rock", "tank"] {
        assert!(
            !is_complete_syllable(s),
            "English word wrongly accepted: {s}"
        );
    }
}

/// The gate still rejects a diacritic that would form a non-syllable, passing the
/// modifier key through as a literal.
#[test]
fn spell_check_blocks_nonsyllable_via_gate() {
    let r = apply_checked("bec", 'f', InputMethod::Telex, ToneStyle::Traditional, true);
    assert_eq!(r.text, "becf");
    assert_eq!(r.kind, TransformKind::Pending);
}

/// Same gate for a consonant stranded before the vowel: `cno` has no syllable to
/// put a tone on, so the tone key stays literal.
#[test]
fn spell_check_blocks_tone_on_misordered_consonant() {
    let r = apply_checked("cno", 's', InputMethod::Telex, ToneStyle::Traditional, true);
    assert_eq!(r.text, "cnos");
    assert_eq!(r.kind, TransformKind::Pending);
}

// --- Extra onsets ------------------------------------------------------------
// UniKey's "Cho phép phụ âm đầu Z, F, W, J": admitted letters open a syllable like
// a native onset. Only the onset widens; the rhyme must still be Vietnamese.

const NONE: ExtraOnsets = ExtraOnsets::NONE;
const ZFWJ: ExtraOnsets = ExtraOnsets::ZFWJ;

fn options(method: InputMethod, extra: ExtraOnsets) -> ComposeOptions {
    ComposeOptions::new(method)
        .with_tone_style(ToneStyle::Traditional)
        .with_syllable_rules(SyllableRules::STANDARD.with_extra_onsets(extra))
}

fn type_under(options: ComposeOptions, keys: &str) -> String {
    keys.chars().fold(String::new(), |buffer, key| {
        apply_with(&buffer, key, options).text
    })
}

fn typed(method: InputMethod, extra: ExtraOnsets, keys: &str) -> String {
    type_under(options(method, extra), keys)
}

#[test]
fn extra_onsets_take_diacritics_in_telex() {
    for (keys, word) in [
        ("zoo", "zô"),
        ("zoos", "zố"),
        ("zuis", "zúi"),
        ("jowf", "jờ"),
        ("fair", "fải"),
        ("faf", "fà"),
        ("was", "wá"),
        ("wow", "wơ"),
        ("Juts", "Jút"),
        ("Just", "Jút"),
        ("Zoo", "Zô"),
        ("ZOO", "ZÔ"),
    ] {
        assert_eq!(typed(InputMethod::Telex, ZFWJ, keys), word, "{keys}");
        assert_eq!(typed(InputMethod::Telex, NONE, keys), keys, "{keys}");
    }
}

#[test]
fn extra_onsets_follow_the_native_key_rules_in_telex() {
    // A `w` before the vowel and a circumflex typed away from its vowel act as they
    // do after a native onset: `twa` → `tă`, `tomo` → `tôm`.
    assert_eq!(typed(InputMethod::Telex, ZFWJ, "fwa"), "fă");
    assert_eq!(typed(InputMethod::Telex, ZFWJ, "fomo"), "fôm");
    assert_eq!(typed(InputMethod::Telex, NONE, "fomo"), "fomo");
    // A word whose rhyme Vietnamese lacks never composes.
    for word in ["file", "from", "jump", "jazz", "with", "zzz"] {
        assert_eq!(typed(InputMethod::Telex, ZFWJ, word), word);
    }
}

#[test]
fn full_telex_keeps_its_leading_w_and_reaches_w_through_ww() {
    for extra in [NONE, ZFWJ] {
        for (keys, word) in [("w", "ư"), ("wa", "ưa"), ("wf", "ừ"), ("wngf", "ừng")] {
            assert_eq!(
                typed(InputMethod::TelexAdvanced, extra, keys),
                word,
                "{keys}"
            );
        }
        assert_eq!(
            typed(InputMethod::TelexAdvanced, extra, "WWindowws"),
            "Windows"
        );
    }
    assert_eq!(typed(InputMethod::TelexAdvanced, ZFWJ, "wwas"), "wá");
    assert_eq!(typed(InputMethod::TelexAdvanced, ZFWJ, "WWas"), "Wá");
    assert_eq!(typed(InputMethod::TelexAdvanced, NONE, "wwas"), "was");
    // `z`, `j` and `f` are no shortcut keys: they work as in plain Telex.
    assert_eq!(typed(InputMethod::TelexAdvanced, ZFWJ, "zoo"), "zô");
    assert_eq!(typed(InputMethod::TelexAdvanced, ZFWJ, "jowf"), "jờ");
}

#[test]
fn extra_onsets_take_diacritics_in_vni() {
    for (keys, word) in [
        ("zo6", "zô"),
        ("zo61", "zố"),
        ("jo72", "jờ"),
        ("fa3i", "fải"),
        ("wa1", "wá"),
        ("Ju1t", "Jút"),
        ("Jut1", "Jút"),
    ] {
        assert_eq!(typed(InputMethod::Vni, ZFWJ, keys), word, "{keys}");
        assert_eq!(typed(InputMethod::Vni, NONE, keys), keys, "{keys}");
    }
}

#[test]
fn only_the_admitted_letters_open_a_syllable() {
    let only_z = options(InputMethod::Telex, ExtraOnsets::Z);
    assert_eq!(type_under(only_z, "zoo"), "zô");
    assert_eq!(type_under(only_z, "fair"), "fair");
}

#[test]
fn spell_check_judges_by_the_same_rules() {
    let checked = |extra, keys| {
        type_under(
            options(InputMethod::Telex, extra).with_spell_check(true),
            keys,
        )
    };
    assert_eq!(checked(ZFWJ, "zoo"), "zô");
    assert_eq!(checked(ZFWJ, "jowf"), "jờ");
    assert_eq!(checked(NONE, "zoo"), "zoo");
    // The gate still refuses a tone on a rhyme Vietnamese lacks.
    assert_eq!(checked(ZFWJ, "fods"), "fods");
}

proptest! {
    /// Admitting extra onsets changes nothing for a word that opens with any other
    /// key: the onset is the only place the rules are read.
    #[test]
    fn extra_onsets_only_touch_words_they_open(
        keys in "[a-eg-ik-vxyA-EG-IK-VXY][a-zA-Z0-9]{0,10}",
    ) {
        for method in [InputMethod::Telex, InputMethod::TelexAdvanced, InputMethod::Vni] {
            prop_assert_eq!(typed(method, ZFWJ, &keys), typed(method, NONE, &keys), "{:?}", method);
        }
    }
}
