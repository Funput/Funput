import Foundation
@testable import Funput

/// A text field in memory. It applies writes the way a client would (typing at the caret
/// replaces the selection or the marked text) and records every call, so tests pin the
/// exact traffic a presenter sends to IMKit, reads included.
final class FakeCompositionSurface: CompositionSurface {
    enum Call: Equatable {
        case insert(String, NSRange?)
        case mark(String, NSRange?)
        case selection
        case text(NSRange)
        case supportsDocumentAccess
        case markedRange
    }

    private(set) var calls: [Call] = []
    private(set) var document = ""
    /// Where the caret is, and how much text after it is selected (an inline suggestion).
    var caret = 0
    var selectionLength = 0
    /// False makes `selection()` answer nil, like a client that cannot place its caret.
    var placesCaret = true
    var acceptsReplacementRanges = true
    /// Behave like Warp's view: claim document access, answer `(0, 0)` for the caret, hand
    /// over no text, and ignore replacement ranges.
    var blind = false
    /// Positions are reported relative to this offset, the way Cursor's editor numbers
    /// from the start of a hidden text area it rebuilds between keystrokes.
    var windowStart = 0
    /// Behave like Claude desktop 18.35363: after a write through a replacement range, go on
    /// reporting the caret and text as they were just before that write, until the next
    /// plain insert at the caret. Writes still land in `document`, as they do on screen.
    var echoesBeforeRewrite = false
    private var stale: (document: String, caret: Int, selectionLength: Int)?
    /// What a Google Docs field (`googleDocsField()`) has taken out of itself.
    private(set) var taken = ""
    private var takesTypedText = false
    /// How the field treats marked text; `typedAMark` once a password field typed one.
    private var marking = Marking.holds
    private var typedAMark = false
    var clientID: String? = "app.funput.tests.client"
    private var marked: NSRange?

    init(document: String = "") {
        self.document = document
        caret = document.utf16.count
    }

    /// Google Docs' hidden input field, as Chrome reports it whatever the document holds: one
    /// placeholder character, selected when focus arrives and before a caret at 1 once
    /// anything is typed. Typed text leaves the field at once (into `taken`); marked text
    /// stays until it is committed.
    static func googleDocsField() -> FakeCompositionSurface {
        let field = FakeCompositionSurface(document: docsPlaceholder)
        field.caret = 0
        field.selectionLength = docsPlaceholder.utf16.count
        field.takesTypedText = true
        return field
    }

    private static let docsPlaceholder = " "

    enum Marking {
        /// Holds marked text and reports its range, like `NSTextView`.
        case holds
        /// `NSSecureTextView`: types the first mark of a word as plain text, ignores later
        /// ones until text is inserted, and reports an empty marked range at its caret.
        case typesFirst
        /// Holds marked text but never reports a marked range, like Warp.
        case holdsUnreported
        /// A WebKit password field (Safari, `WKWebView`): types a one-letter ASCII mark as
        /// plain text, beeps at any other, and never reports a marked range.
        case typesUnreported
    }

    /// A password field that cannot hold marked text (`Marking.typesFirst`).
    static func passwordField() -> FakeCompositionSurface {
        let field = FakeCompositionSurface()
        field.marking = .typesFirst
        return field
    }

    /// Warp's view: shows marked text without ever reporting it (`Marking.holdsUnreported`),
    /// and answers `(0, 0)` for the caret (`blind`).
    static func unreportedMarksField() -> FakeCompositionSurface {
        let field = FakeCompositionSurface()
        field.marking = .holdsUnreported
        field.blind = true
        return field
    }

    /// A WebKit password field (`Marking.typesUnreported`).
    static func webKitPasswordField() -> FakeCompositionSurface {
        let field = FakeCompositionSurface()
        field.marking = .typesUnreported
        return field
    }

    var reads: [Call] {
        calls.filter { if case .selection = $0 { true } else if case .text = $0 { true } else { false } }
    }

    func insert(_ text: String, replacing range: NSRange?) {
        calls.append(.insert(text, range))
        if range == nil {
            stale = nil
        } else if echoesBeforeRewrite, stale == nil {
            stale = (document, caret, selectionLength)
        }
        write(text, over: blind ? nil : range)
        marked = nil
        typedAMark = false
        if takesTypedText {
            // Everything but the placeholder leaves; typing over the selected one replaced it.
            taken += document.hasPrefix(Self.docsPlaceholder)
                ? String(document.dropFirst(Self.docsPlaceholder.count)) : document
            replaceDocument(Self.docsPlaceholder)
        }
    }

    func mark(_ text: String, replacing range: NSRange?) {
        calls.append(.mark(text, range))
        if marking == .typesFirst {
            if !typedAMark, !text.isEmpty { write(text, over: range); typedAMark = true }
            return
        }
        if marking == .typesUnreported {
            if text.utf16.count == 1, text.unicodeScalars.allSatisfy(\.isASCII) { write(text, over: range) }
            return
        }
        let start = write(text, over: blind ? nil : range)
        marked = text.isEmpty ? nil : NSRange(location: start, length: text.utf16.count)
    }

    func markedRange() -> NSRange? {
        calls.append(.markedRange)
        switch marking {
        case .holds: return marked
        case .typesFirst: return typedAMark ? NSRange(location: caret, length: 0) : nil
        case .holdsUnreported, .typesUnreported: return nil
        }
    }

    /// The marked text on screen, whether or not the field reports it.
    var shownMarkedText: String? {
        marked.map { (document as NSString).substring(with: $0) }
    }

    func selection() -> NSRange? {
        calls.append(.selection)
        if blind { return NSRange(location: 0, length: 0) }
        guard placesCaret else { return nil }
        let (caret, length) = stale.map { ($0.caret, $0.selectionLength) } ?? (caret, selectionLength)
        return NSRange(location: caret - windowStart, length: length)
    }

    func text(in range: NSRange) -> String? {
        calls.append(.text(range))
        let absolute = NSRange(location: range.location + windowStart, length: range.length)
        let document = stale?.document ?? document
        guard !blind, absolute.location >= 0, NSMaxRange(absolute) <= document.utf16.count else { return nil }
        return (document as NSString).substring(with: absolute)
    }

    var supportsDocumentAccess: Bool {
        calls.append(.supportsDocumentAccess)
        return acceptsReplacementRanges
    }

    /// Simulate the user, or the app, editing the document behind Funput's back.
    func replaceDocument(_ text: String) {
        stale = nil
        document = text
        caret = text.utf16.count
        selectionLength = 0
        marked = nil
    }

    /// The app's own Backspace, which runs when Funput does not consume the key.
    func deleteBackward() {
        let target = selectionLength > 0
            ? NSRange(location: caret, length: selectionLength)
            : NSRange(location: caret - 1, length: 1)
        document = (document as NSString).replacingCharacters(in: target, with: "")
        caret = target.location
        selectionLength = 0
    }

    func clearCalls() {
        calls.removeAll()
    }

    /// Replace `range` (shifted into document positions), or else the marked text, or else
    /// the selection, with `text`; returns where the text starts.
    @discardableResult
    private func write(_ text: String, over range: NSRange?) -> Int {
        let target = range.map { NSRange(location: $0.location + windowStart, length: $0.length) }
            ?? marked ?? NSRange(location: caret, length: selectionLength)
        document = (document as NSString).replacingCharacters(in: target, with: text)
        caret = target.location + text.utf16.count
        selectionLength = 0
        return target.location
    }
}
