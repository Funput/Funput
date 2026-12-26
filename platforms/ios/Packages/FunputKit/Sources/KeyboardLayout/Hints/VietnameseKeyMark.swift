/// A Vietnamese mark a key types, as printed on its keycap.
///
/// Telex prints them on letters and VNI on digits; both take the glyph and its spoken name
/// from here, and the renderer uses the same list to tell a mark from a digit hint.
public enum VietnameseKeyMark: CaseIterable, Hashable, Sendable {
    case acute, grave, hookAbove, tilde, dotBelow
    case circumflex, horn, breve, stroke
    case clear

    public var glyph: String {
        switch self {
        case .acute: "´"
        case .grave: "`"
        case .hookAbove: "\u{0309}"
        case .tilde: "˜"
        case .dotBelow: "\u{0323}"
        case .circumflex: "ˆ"
        case .horn: "+"
        case .breve: "˘"
        case .stroke: "đ"
        case .clear: "×"
        }
    }

    /// The mark's Vietnamese name, for VoiceOver.
    public var name: String {
        switch self {
        case .acute: "dấu sắc"
        case .grave: "dấu huyền"
        case .hookAbove: "dấu hỏi"
        case .tilde: "dấu ngã"
        case .dotBelow: "dấu nặng"
        case .circumflex: "dấu mũ"
        case .horn: "dấu móc"
        case .breve: "dấu trăng"
        case .stroke: "chữ đ"
        case .clear: "xóa dấu"
        }
    }

    public init?(glyph: String) {
        guard let mark = Self.allCases.first(where: { $0.glyph == glyph }) else { return nil }
        self = mark
    }
}
