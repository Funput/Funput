//! Onset clusters of Tây Nguyên place and ethnic names. Every entry cites a real
//! name that needs it; a cluster, or a rhyme after a shared one, is added only
//! with one.

use crate::unicode::marks::is_vowel;

/// How far a cluster onset vouches for the rest of the word.
///
/// Judged on the keys that spell the cluster, not the letters: Telex strokes a
/// `d` from a later one (`droid` → `đroi`), so `đr` shares English's `dr`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ClusterKind {
    /// English begins words with it too (`green`, `plans`), so it takes only the
    /// rhymes of the names that need it ([`shared_cluster_takes`]). Any other
    /// rhyme is English's, and auto-restore gives `grên` back as `green`.
    Shared,
    /// No English word begins with it, so the cluster alone proves the word is a
    /// name and the rhyme is taken as written (`Kpă`, `Dliê`).
    Distinct,
}

/// Each shared cluster with the only rhymes it takes: toneless and lowercase, the
/// shape kept and a final `k` read as `c`, as [`toneless_rhyme`] spells them.
///
/// The list is the names, not the words to keep out: it is short and settled,
/// where English is open-ended, so a word no dictionary holds (`prams` → `prám`)
/// still restores.
///
/// [`toneless_rhyme`]: crate::validation::coda::toneless_rhyme
const SHARED: &[(&str, &[&str])] = &[
    ("bh", &["ôc"]),         // Ea Bhốk
    ("bl", &[]),             // Blơr: its final `r` is VNI's (`closes_with_name_final`)
    ("br", &["âu"]),         // Brâu
    ("dr", &["ăng", "ang"]), // Ea Drăng, Chư Drăng; Pơng Drang
    ("đr", &["ăc"]),         // M'Đrắk
    ("gl", &["ong"]),        // Đắk Glong
    ("gr", &["ai"]),         // Ia Grai
    ("kl", &["y"]),          // Ea Kly
    ("kr", &["ông", "ơng"]), // Krông Pắc, Krông Búk; Đắk Krơng
    ("phl", &["ăc", "ao"]),  // Phlắc Khlá; Khlá Phlạo
    ("pl", &["ông"]),        // Kon Plông
    ("pr", &["ông"]),        // Chư Prông
];

const DISTINCT: &[&str] = &[
    "dl",  // Cư Dliê M'nông
    "hđr", // Hđrung
    "hm",  // Chư Hmu
    "hn",  // Hning
    "hr",  // Hrê, Chư Hreng
    "kb",  // Kbang
    "kd",  // Ia Kdăm
    "kđr", // Kđrao
    "khl", // Khlá Phlạo
    "km",  // Kmun
    "kp",  // Kpă, Kpăng
    "kt",  // Cư KTy, Ktul
    "ktl", // Ktlê
    "mđh", // Mđhur
    "mr",  // Ia Mrơn
    "rc",  // Chư Rcăm
    "rl",  // Rlâm
    "rs",  // Ia Rsươm
    "tb",  // Tbuăn
    "xr",  // Xrê
    "xt",  // Xtiêng
];

/// The kind of cluster `onset` is, if it is one. Case-blind, `Đ` included.
///
/// Hot path: onset matching asks this of every prefix it tries (`trư`, `tr`), so
/// anything but two or more consonants is turned away before the lists.
pub(crate) fn cluster_kind(onset: &str) -> Option<ClusterKind> {
    if onset.chars().nth(1).is_none() || onset.chars().any(is_vowel) {
        return None;
    }
    if DISTINCT.iter().any(|entry| same_letters(onset, entry)) {
        Some(ClusterKind::Distinct)
    } else if shared_rhymes(onset).is_some() {
        Some(ClusterKind::Shared)
    } else {
        None
    }
}

/// Whether `rhyme` (toneless, lowercase) may follow `onset`: always, unless the
/// onset is a shared cluster, which takes only its names' rhymes. `krông` stands,
/// `grên` is `green` (#818).
pub(crate) fn shared_cluster_takes(onset: &str, rhyme: &str) -> bool {
    shared_rhymes(onset).is_none_or(|rhymes| rhymes.contains(&rhyme))
}

/// The rhymes `onset` takes, when it is a shared cluster.
fn shared_rhymes(onset: &str) -> Option<&'static [&'static str]> {
    SHARED
        .iter()
        .find(|(cluster, _)| same_letters(onset, cluster))
        .map(|&(_, rhymes)| rhymes)
}

/// `onset` spells `entry` (lowercase) in any case. An onset carries no diacritic,
/// so ASCII folding plus `Đ` covers every letter one can hold. The byte length
/// (the same for `Đ` and `đ`) rejects most entries up front.
pub(super) fn same_letters(onset: &str, entry: &str) -> bool {
    if onset.len() != entry.len() {
        return false;
    }
    if onset.is_ascii() {
        return onset.eq_ignore_ascii_case(entry);
    }
    let fold = |c: char| {
        if c == 'Đ' {
            'đ'
        } else {
            c.to_ascii_lowercase()
        }
    };
    onset.chars().map(fold).eq(entry.chars())
}
