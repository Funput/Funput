//! The final `k` of Tây Nguyên names (`Đắk`, `Lắk`, `Búk`), which writes the same
//! stop as a native final `c`.
//!
//! [`normalized_coda`] reads every lone final `k` as `c`, so a name composes and
//! takes its tone while it is typed. Once the syllable is judged whole, only the
//! names below keep it: English ends words in `k` too (`ask` → `ák`, `books` →
//! `bốk`), and any other syllable is given back as typed (#818). A distinct
//! cluster already proves a name, so any final `k` stands after one (`Kpắk`).
//!
//! [`normalized_coda`]: crate::validation::coda::normalized_coda

use crate::validation::parse::SyllableParts;

use super::admits;
use super::clusters::same_letters;

/// The syllables that end in `k`, as onset and toneless rhyme with the `k` read
/// as `c` ([`toneless_rhyme`]). Each cites the names that need it.
///
/// English restore never takes back a word holding `đ`, so the `đ` entries do not
/// guard restore: they keep those names whole for the other readers of the
/// verdict, such as typo correction and suggestions.
///
/// [`toneless_rhyme`]: crate::validation::coda::toneless_rhyme
const NAMES: &[(&str, &str)] = &[
    ("đ", "ăc"),  // Đắk Lắk, Đắk Nông, Đăk Glei
    ("đ", "ac"),  // Đak Pơ, Đak Đoa
    ("l", "ăc"),  // Đắk Lắk
    ("b", "uc"),  // Krông Búk
    ("bh", "ôc"), // Ea Bhốk
    ("đr", "ăc"), // M'Đrắk
];

/// Whether a syllable with toneless rhyme `rhyme` may stand: always, unless it
/// ends in a lone `k`, its onset is no distinct cluster, and it is none of the
/// names (`ták`, `ák` are refused; `Đắk`, `Kpắk` stand).
pub(crate) fn final_k_takes(parts: &SyllableParts, rhyme: &str) -> bool {
    !ends_in_lone_k(parts)
        || admits(parts.onset)
        || NAMES
            .iter()
            .any(|&(onset, name)| name == rhyme && same_letters(parts.onset, onset))
}

fn ends_in_lone_k(parts: &SyllableParts) -> bool {
    let mut coda = parts.coda_chars();
    matches!(coda.next(), Some('k' | 'K')) && coda.next().is_none()
}
