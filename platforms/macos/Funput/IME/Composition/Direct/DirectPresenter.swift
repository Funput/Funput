import Foundation

/// The composing word written into the document as ordinary text and rewritten in place
/// when a tone or shape mark lands. Nothing is marked, so nothing is underlined: typing
/// feels the way it does on Windows.
///
/// No document position is kept. Some clients renumber between keystrokes (Cursor's editor
/// answers from a hidden text area it rebuilds), so a rewrite is measured back from where
/// the caret is at that moment. Before rewriting, the presenter checks that the text right
/// before the caret is still the word it wrote. Anything else means the app or the user
/// changed the text, and the word is dropped rather than written over someone else's.
struct DirectPresenter: CompositionPresenter {
    /// What the document holds just before the caret: the last text written for this word.
    private(set) var shown = ""
    /// The last read that found the word, kept for a client that goes on repeating it after
    /// the rewrite (`StaleEcho`). Any step that makes the client read afresh forgets it.
    private var echo: StaleEcho?

    var writesIntoDocument: Bool { true }

    /// Letters added at the end are typed at the caret and need no document read; most
    /// keystrokes are those. Only a rewrite asks the client where the word is.
    mutating func show(_ text: String, on surface: CompositionSurface) -> CompositionOutcome {
        guard let edit = DirectEdit.edit(from: shown, to: text) else { return .shown }
        guard edit.replacedTail > 0 else {
            surface.insert(edit.text, replacing: nil)
            shown = text
            echo = nil
            return .shown
        }
        switch Self.locate(shown, on: surface) {
        case .found(let selection):
            echo = StaleEcho(selection: selection, text: shown)
            surface.insert(edit.text, replacing: DirectEdit.rewriteRange(edit, selection: selection))
            shown = text
            return .rewritten
        case .moved(let selection, let read):
            if Self.takesTypedTextAway(selection) { return .unsupported }
            guard let echo, echo.matches(selection: selection, text: read, shownLength: shown.utf16.count)
            else { return .dropped }
            // Not `.rewritten`: a read known to be stale proves nothing about the client.
            surface.insert(edit.text, replacing: DirectEdit.rewriteRange(edit, selection: echo.selection))
            shown = text
            return .shown
        case .unknown: return .unsupported
        }
    }

    /// Writes the final form first (an expanded shortcut, a word restored to English), then
    /// the boundary. If that rewrite is refused, the document keeps the word as it was shown,
    /// and the boundary the user typed still lands.
    mutating func commit(_ word: String, boundary: String, on surface: CompositionSurface) {
        _ = show(word, on: surface)
        if !boundary.isEmpty { surface.insert(boundary, replacing: nil) }
    }

    /// Backspace is never answered with a write. Chromium forwards the original key to the
    /// page whenever an input method writes through a replacement range, so a rewrite here
    /// would be followed by the page deleting one more character. The app deletes the last
    /// character itself; if the engine changed more than that (a tone moving back as a final
    /// consonant goes), the next key's `show` reconciles the document.
    mutating func backspace(to text: String, on surface: CompositionSurface) -> Bool {
        shown = String(shown.dropLast())
        echo = nil
        return false
    }

    /// The word is already in the document, right before the character Backspace is about to
    /// delete, so nothing is written: the app deletes that character and the word is live.
    mutating func reopen(_ word: String, replacing range: NSRange, on surface: CompositionSurface) -> Bool {
        shown = word
        echo = nil
        return false
    }

    enum Location: Equatable {
        case found(selection: NSRange)
        /// `text` is what the client showed where the word should be; nil when it showed
        /// nothing, or the caret is too close to the start to hold the word.
        case moved(selection: NSRange, text: String?)
        case unknown
    }

    /// Where `text` is, as the client tells it: it must end where the selection starts and
    /// read exactly `text`. A caret the client cannot place is `unknown`; any other mismatch,
    /// including a caret too close to the start to hold the text, is `moved`.
    static func locate(_ text: String, on surface: CompositionSurface) -> Location {
        guard let selection = surface.selection() else { return .unknown }
        let range = DirectEdit.wordRange(length: text.utf16.count, selection: selection)
        let read = range.flatMap { surface.text(in: $0) }
        return read == text ? .found(selection: selection) : .moved(selection: selection, text: read)
    }

    /// What the client shows before its caret, asked before anything is written.
    enum Probe: Equatable {
        /// It hands over the character there: its answers describe a real document.
        case readsText
        case showsNothing
        /// It is a field that hands typed text on at once (`takesTypedTextAway`).
        case takesTextAway
    }

    static func probe(on surface: CompositionSurface) -> Probe {
        guard let selection = surface.selection() else { return .showsNothing }
        if takesTypedTextAway(selection) { return .takesTextAway }
        guard selection.length == 0, selection.location > 0,
            let before = surface.text(in: NSRange(location: selection.location - 1, length: 1)),
            !before.isEmpty
        else { return .showsNothing }
        return .readsText
    }

    /// Whether `selection` belongs to a field that hands typed text on at once, so nothing
    /// written into it can be rewritten. Google Docs takes input that way (#710): whatever
    /// the document holds, Chrome reports its hidden field as the one placeholder character
    /// it keeps, selected when focus arrives and before the caret once anything is typed.
    /// A real field looks the same only around exactly one character, and is then merely
    /// underlined.
    static func takesTypedTextAway(_ selection: NSRange) -> Bool {
        selection == NSRange(location: 0, length: 1) || selection == NSRange(location: 1, length: 0)
    }
}
