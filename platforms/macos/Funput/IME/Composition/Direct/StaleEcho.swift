import Foundation

/// The last read of the composing word that a client answered correctly, kept so a client
/// that goes on repeating that answer can still have the word rewritten.
///
/// Claude desktop 18.35363 (Electron 45.6) does this. After a write through a replacement
/// range it shows the new text on screen, but keeps reporting the document as it was before
/// the write, same caret and same text, and was measured still doing so 516 ms later. Only
/// the next plain insert at the caret refreshes it. A word needing two rewrites in a row
/// (`roi` to `rôi` to `rồi`) therefore failed the check before the second one, and the tone
/// key fell through to the app as a digit.
///
/// Repeating the write is safe when the client answers with exactly this read again and the
/// word is still as long as the text it read. Either the client is stale, and the word sits
/// where it was with the same length, so the same range measured from the same caret holds
/// its tail. Or the document really does hold the old text at that caret, and rewriting the
/// same-length tail still leaves the intended word. Anything the user or the app did in
/// between moves the caret or changes the text, and the word is dropped as before.
///
/// A read with text selected after the caret (an inline suggestion) is never repeated: the
/// first rewrite replaced that suggestion, so the same range might now cover real text.
struct StaleEcho: Equatable {
    /// The selection the client reported when it last showed the word.
    let selection: NSRange
    /// The word as it read then, right before that selection.
    let text: String

    /// Whether a read that no longer shows the word is this one repeated. `text` is what the
    /// client showed just now, and `shownLength` the UTF-16 length of the word as Funput
    /// last wrote it: tone and shape marks keep it, a letter added or removed does not.
    func matches(selection: NSRange, text: String?, shownLength: Int) -> Bool {
        selection.length == 0 && selection == self.selection && text == self.text
            && shownLength == self.text.utf16.count
    }
}
