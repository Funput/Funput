/// How big the Vietnamese marks printed on the keys are.
///
/// A tone mark fills only a sliver of its font's height, so at a hint's usual size it is a
/// speck. The marks therefore have a size of their own, apart from the theme's label size.
public enum KeyHintSize: String, CaseIterable, Hashable, Sendable, Codable {
    /// Medium, or large once the reader has asked iOS for larger text.
    case automatic
    case medium
    case large
}
