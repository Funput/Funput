#if canImport(UIKit)
import KeyboardLayout
import ThemeSchema
import UIKit

/// The font and colour a Vietnamese mark is printed in.
struct KeyMarkStyle {
    let font: UIFont
    let color: AdaptiveThemeColor

    init(mark: VietnameseKeyMark, isLarge: Bool, theme: ResolvedTheme) {
        // Letters a theme enlarges leave less room beside them, so the marks do not grow with
        // them; they are sized to be read at the theme's normal scale already.
        var theme = theme
        theme.fontScale = min(theme.fontScale, 1)
        let (size, weight) = Self.metrics(of: mark, isLarge: isLarge)
        font = KeyLabelTypography.font(size: size, base: weight, theme: theme)
        color = isLarge ? theme.label : theme.secondaryLabel
    }

    /// An accent fills about a sixth of its point size, while `đ`, `+` and `×` are as tall as
    /// letters and would run into the key's own label at an accent's size or weight.
    private static func metrics(of mark: VietnameseKeyMark, isLarge: Bool) -> (CGFloat, UIFont.Weight) {
        switch mark {
        case .stroke, .horn, .clear: isLarge ? (12, .semibold) : (11, .medium)
        default: isLarge ? (20, .bold) : (16, .medium)
        }
    }
}

public extension KeyHintSize {
    /// Whether marks are drawn large for a reader whose iOS text size is `category`.
    func drawsLargeMarks(at category: UIContentSizeCategory) -> Bool {
        switch self {
        case .medium: false
        case .large: true
        case .automatic: category != .unspecified && category >= .extraExtraLarge
        }
    }
}
#endif
