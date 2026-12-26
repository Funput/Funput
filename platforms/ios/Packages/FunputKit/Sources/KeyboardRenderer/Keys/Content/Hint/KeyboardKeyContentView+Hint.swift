#if canImport(UIKit)
import KeyboardLayout
import UIKit

/// The hint in a key's corner: a Vietnamese mark, a digit or symbol, or both side by side.
extension KeyboardKeyContentView {
    func applyHint(spec: KeySpec, presentation: KeyboardPresentation, traits: UITraitCollection) {
        let theme = presentation.theme
        let hint = KeyHintContent(spec: spec)
        let isSpace = spec.role == .space

        secondaryLabel.text = hint.text
        secondaryLabel.textColor = theme.secondaryLabel.uiColor(for: traits)
        secondaryLabel.font = KeyboardKeyContentStyle.hintFont(theme: theme, placement: spec.labelPlacement)
        secondaryLabel.textAlignment = spec.labelPlacement == .bottomCenter ? .center : .right
        secondaryLabel.isHidden = hint.text == nil || isSpace

        markLabel.text = hint.mark?.glyph
        markLabel.isHidden = hint.mark == nil || isSpace
        guard let mark = hint.mark else { return }
        let isLarge = presentation.keyHintSize.drawsLargeMarks(at: traits.preferredContentSizeCategory)
        let style = KeyMarkStyle(mark: mark, isLarge: isLarge, theme: theme)
        markLabel.font = style.font
        markLabel.textColor = style.color.uiColor(for: traits)
        markLabel.setNeedsDisplay()
    }

    func layoutMark() {
        guard !markLabel.isHidden else { return }
        let textWidth = secondaryLabel.isHidden ? 0 : secondaryLabel.intrinsicContentSize.width
        markLabel.place(
            inkTopCenter: KeyboardKeyContentGeometry.markTopCenter(in: bounds, besideTextOfWidth: textWidth)
        )
    }
}
#endif
