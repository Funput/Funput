#if canImport(UIKit)
import CoreText
import UIKit

/// Draws a Vietnamese mark by its ink instead of its font's baseline.
///
/// Accents sit near the top of a line and the dot below sits under it, so labels that share a
/// baseline print them at different heights. Placing the ink itself puts every mark's top edge
/// on one line, and keeps a mark whose ink lies outside its advance from being clipped.
final class KeyMarkLabel: UILabel {
    /// Room around the ink for its antialiased edge.
    static let bleed: CGFloat = 1

    /// The mark's drawn outline, relative to its baseline with y pointing up.
    var inkBounds: CGRect {
        line.map { CTLineGetBoundsWithOptions($0, .useGlyphPathBounds) } ?? .zero
    }

    /// Where the ink lands in the superview's coordinates.
    var inkFrame: CGRect {
        CGRect(origin: CGPoint(x: frame.minX + Self.bleed, y: frame.minY + Self.bleed), size: inkBounds.size)
    }

    /// Frames the label so the top of its ink is centered on `anchor`.
    func place(inkTopCenter anchor: CGPoint) {
        let ink = inkBounds
        let scale = max(traitCollection.displayScale, 1)
        let x = ((anchor.x - ink.width / 2) * scale).rounded() / scale
        frame = CGRect(
            x: x - Self.bleed,
            y: anchor.y - Self.bleed,
            width: ceil(ink.width) + Self.bleed * 2,
            height: ceil(ink.height) + Self.bleed * 2
        )
    }

    override func drawText(in rect: CGRect) {
        guard let line, let context = UIGraphicsGetCurrentContext() else { return }
        let ink = CTLineGetBoundsWithOptions(line, .useGlyphPathBounds)
        context.saveGState()
        defer { context.restoreGState() }
        context.setFillColor(textColor.cgColor)
        context.textMatrix = CGAffineTransform(scaleX: 1, y: -1)
        context.textPosition = CGPoint(
            x: rect.minX + Self.bleed - ink.minX,
            y: rect.minY + Self.bleed + ink.maxY
        )
        CTLineDraw(line, context)
    }

    private var line: CTLine? {
        guard let text, !text.isEmpty, let font else { return nil }
        let usesContextColor = NSAttributedString.Key(kCTForegroundColorFromContextAttributeName as String)
        return CTLineCreateWithAttributedString(
            NSAttributedString(string: text, attributes: [.font: font, usesContextColor: true])
        )
    }
}
#endif
