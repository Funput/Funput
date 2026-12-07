import Foundation

extension FunputComposer {
    /// Let Advanced Telex type `ơ` with `[` and `ư` with `]` (on, the default), or keep
    /// both keys as punctuation that ends the word (off). Telex and VNI ignore it. Its
    /// own FFI call, like the gõ tắt switches, so `configure` leaves it alone; flipping
    /// it under Advanced Telex drops the word being composed.
    func setBracketVowels(_ on: Bool) {
        funput_set_bracket_vowels(handle, on)
    }

    /// Whether `scalar` ends the word being typed. Spaces and ASCII punctuation do,
    /// except a `[` or `]` the engine takes as a vowel: that part of the rule depends on
    /// the method and the bracket switch, so it is asked of the engine rather than kept
    /// here as a second copy that could drift from it.
    func isWordBoundary(_ scalar: Unicode.Scalar) -> Bool {
        InputEventPolicy.isBoundary(scalar) && !funput_composes_bracket(handle, scalar.value)
    }
}
