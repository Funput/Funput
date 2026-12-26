import KeyboardLayout
import Testing
import ThemeSchema
import UIKit
@testable import KeyboardRenderer

@MainActor
@Suite("Vietnamese marks on the keys")
struct KeyMarkRenderingTests {
    /// An iPhone key in portrait and in landscape.
    nonisolated static let keySizes = [CGSize(width: 34, height: 43), CGSize(width: 60, height: 29)]
    private let telexMarks: [VietnameseKeyMark] = [.acute, .grave, .hookAbove, .tilde, .dotBelow, .clear]

    @Test("Every mark hangs from one line, the dot below included", arguments: keySizes)
    func sharedTopEdge(size: CGSize) throws {
        for hintSize in [KeyHintSize.medium, .large] {
            let accent = try drawnTop(of: .acute, hintSize: hintSize, size: size)
            for mark in VietnameseKeyMark.allCases {
                let top = try drawnTop(of: mark, hintSize: hintSize, size: size)
                #expect(abs(top - accent) <= 0.5, "\(mark) at \(hintSize)")
            }
        }
    }

    @Test("No mark is clipped or leaves its key", arguments: keySizes)
    func marksStayWhole(size: CGSize) throws {
        for mark in VietnameseKeyMark.allCases {
            let view = content(mark.glyph, hintSize: .large, size: size)
            let drawn = try #require(MarkInk.drawnBounds(of: view.markLabel))
            let ink = view.markLabel.inkBounds
            #expect(abs(drawn.width - ink.width) <= 1 && abs(drawn.height - ink.height) <= 1, "\(mark)")
            #expect(view.bounds.contains(view.markLabel.inkFrame), "\(mark)")
        }
    }

    @Test("Marks stay clear of the digit they are printed beside", arguments: keySizes)
    func marksClearTheLabel(size: CGSize) throws {
        for spec in StandardKeyboardLayouts.letters(.vni).rows[0].keys {
            let view = content(spec: spec, hintSize: .large, size: size)
            let digit = try #require(MarkInk.drawnBounds(of: view.label))
                .offsetBy(dx: view.label.frame.minX, dy: view.label.frame.minY)
            #expect(!digit.intersects(view.markLabel.inkFrame), "\(spec.label)")
        }
    }

    @Test("Marks grow well past the 9pt hint they replace")
    func marksAreLarger() {
        let old = KeyMarkLabel()
        old.font = .systemFont(ofSize: 9, weight: .medium)
        for mark in telexMarks where mark != .clear {
            old.text = mark.glyph
            let medium = content(mark.glyph, hintSize: .medium).markLabel.inkBounds.height
            let large = content(mark.glyph, hintSize: .large).markLabel.inkBounds.height
            #expect(medium >= old.inkBounds.height * 1.6, "\(mark)")
            #expect(large > medium && large >= old.inkBounds.height * 2, "\(mark)")
        }
    }

    @Test("Beside a digit only the mark grows, and it stays clear of the digit")
    func markBesideDigit() throws {
        let row = StandardKeyboardLayouts.letters(.telex, showsNumberRow: false).rows[0]
        let spec = try #require(row.keys.first { $0.label == "r" })
        let view = content(spec: spec, hintSize: .large)
        #expect(view.markLabel.text == VietnameseKeyMark.hookAbove.glyph)
        #expect(view.secondaryLabel.text == "4")
        #expect(view.secondaryLabel.font.pointSize == 9)
        let digitLeft = view.secondaryLabel.frame.maxX - view.secondaryLabel.intrinsicContentSize.width
        #expect(view.markLabel.inkFrame.maxX <= digitLeft)
    }

    @Test("The iPad's centered hints stay one plain label")
    func padHintsAreUnchanged() {
        let spec = KeySpec(id: "c", label: "c", role: .character, secondaryLabel: "+", labelPlacement: .bottomCenter)
        let view = content(spec: spec, hintSize: .large)
        #expect(view.markLabel.isHidden)
        #expect(view.secondaryLabel.text == "+" && view.secondaryLabel.font.pointSize == 12)
    }

    @Test("Large marks take the letter's colour and medium ones the hint's")
    func colors() {
        let theme = ResolvedTheme.funputGlass
        let style = { KeyMarkStyle(mark: .acute, isLarge: $0, theme: theme) }
        #expect(style(true).color == theme.label)
        #expect(style(false).color == theme.secondaryLabel)
    }

    private func drawnTop(of mark: VietnameseKeyMark, hintSize: KeyHintSize, size: CGSize) throws -> CGFloat {
        let label = content(mark.glyph, hintSize: hintSize, size: size).markLabel
        return label.frame.minY + (try #require(MarkInk.drawnBounds(of: label))).minY
    }

    private func content(
        _ hint: String, hintSize: KeyHintSize, size: CGSize = keySizes[0]
    ) -> KeyboardKeyContentView {
        content(spec: KeySpec(id: "k", label: "5", role: .vniModifier, secondaryLabel: hint), hintSize: hintSize, size: size)
    }

    private func content(
        spec: KeySpec, hintSize: KeyHintSize, size: CGSize = keySizes[0]
    ) -> KeyboardKeyContentView {
        let view = KeyboardKeyContentView(frame: CGRect(origin: .zero, size: size))
        view.apply(
            spec: spec,
            presentation: KeyboardPresentation(keyHintSize: hintSize),
            traits: UITraitCollection(userInterfaceStyle: .light)
        )
        view.layoutIfNeeded()
        return view
    }
}
