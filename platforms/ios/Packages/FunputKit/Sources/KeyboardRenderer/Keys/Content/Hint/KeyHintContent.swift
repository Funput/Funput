#if canImport(UIKit)
import KeyboardLayout

/// A key's hint split into the Vietnamese mark it types and the plain text beside it.
///
/// On a compact page Telex's `r` prints both the hook above and the digit 4. Only the mark is
/// drawn large; the digit keeps the size every other digit hint has.
struct KeyHintContent: Equatable {
    let mark: VietnameseKeyMark?
    let text: String?

    init(spec: KeySpec) {
        // The iPad prints its hints centered above the letter, symbols such as `+` among them,
        // and slides them into the letter's place on a pull down. Those stay one plain label.
        guard spec.labelPlacement == .center, let hint = spec.secondaryLabel,
              let first = hint.split(separator: " ").first,
              let mark = VietnameseKeyMark(glyph: String(first))
        else {
            mark = nil
            text = spec.secondaryLabel
            return
        }
        self.mark = mark
        let rest = hint.dropFirst(first.count + 1)
        text = rest.isEmpty ? nil : String(rest)
    }
}
#endif
