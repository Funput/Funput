/// The marks VNI types with the digits 1 to 9 and 0, in the row's order.
private let vniRowMarks: [VietnameseKeyMark] = [
    .acute, .grave, .hookAbove, .tilde, .dotBelow, .circumflex, .horn, .breve, .stroke, .clear,
]

enum TopNumberRowMode {
    case vniModifiers
    case plainCharacter
    case plainPunctuation
}

func topNumberRowForLetters(_ inputMethod: KeyboardInputMethod) -> KeyboardRow {
    topNumberRow(for: inputMethod, pageID: "letters-\(inputMethod.rawValue)")
}

/// The digit row for any page that composes Vietnamese, so VNI gets its tone modifiers
/// and their hints wherever composition is live — not only on the letters page.
func topNumberRow(for inputMethod: KeyboardInputMethod, pageID: String) -> KeyboardRow {
    topNumberRow(inputMethod == .vni ? .vniModifiers : .plainCharacter, pageID: pageID)
}

func topNumberRow(_ mode: TopNumberRowMode, pageID: String) -> KeyboardRow {
    let keys = (0..<10).map { index -> KeySpec in
        let digit = index == 9 ? 0 : index + 1
        let label = String(digit)
        switch mode {
        case .vniModifiers:
            return KeySpec(
                id: "vni-\(pageID)-\(digit)",
                label: label,
                role: .vniModifier,
                secondaryLabel: vniRowMarks[index].glyph,
                accessibilityLabel: vniRowMarks[index].name.capitalizedFirstLetter
            )
        case .plainCharacter:
            return KeySpec(id: "digit-\(pageID)-\(digit)", label: label, role: .character)
        case .plainPunctuation:
            return KeySpec(id: "digit-\(pageID)-\(digit)", label: label, role: .punctuation)
        }
    }
    return KeyboardRow(keys: keys, isNumberRow: true)
}

private extension String {
    var capitalizedFirstLetter: String { prefix(1).uppercased() + dropFirst() }
}
