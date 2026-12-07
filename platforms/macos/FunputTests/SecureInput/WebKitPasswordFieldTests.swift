import XCTest
@testable import Funput

/// Safari's password fields, and every other WebKit one, type a one-letter mark as plain text
/// and report no marked range, so composing the probed key again typed every letter twice
/// (#826). Their caret, moved past the probe, is their answer.
@MainActor
final class WebKitPasswordFieldTests: XCTestCase {
    private func makeGuard() -> SecureInputGuard {
        SecureInputGuard(secureInputEnabled: { true })
    }

    func testTheProbedKeyIsTypedOnceAndEveryLaterKeyGoesRaw() {
        var guarded = makeGuard()
        let field = FakeCompositionSurface.webKitPasswordField()
        XCTAssertEqual(guarded.decide(typing: "a", on: field), .typed)
        XCTAssertEqual(field.document, "a", "the probe typed the key once")
        XCTAssertEqual(guarded.decide(typing: "b", on: field), .handOver)
        XCTAssertEqual(guarded.decide(typing: "1", on: field, composing: true), .handOver)
        XCTAssertEqual(guarded.decide(typing: nil, on: field), .handOver)
        XCTAssertEqual(field.calls, [.selection, .mark("a", nil), .markedRange, .selection], "probed once")
    }

    func testAKeyAfterTextAlreadyInTheFieldIsTypedOnce() {
        var guarded = makeGuard()
        let field = FakeCompositionSurface.webKitPasswordField()
        field.replaceDocument("abc")
        XCTAssertEqual(guarded.decide(typing: "d", on: field), .typed)
        XCTAssertEqual(field.document, "abcd")
    }

    func testTypingOverASelectionCountsAsTyped() {
        var guarded = makeGuard()
        let field = FakeCompositionSurface.webKitPasswordField()
        field.replaceDocument("old")
        field.caret = 0
        field.selectionLength = 3
        XCTAssertEqual(guarded.decide(typing: "a", on: field), .typed)
        XCTAssertEqual(field.document, "a")
    }

    /// Without a caret to compare, the field has not answered: it composes as before, and
    /// the key the probe typed is typed again (the doubling of #826 remains there).
    func testAFieldThatCannotPlaceItsCaretKeepsComposing() {
        var guarded = makeGuard()
        let field = FakeCompositionSurface.webKitPasswordField()
        field.placesCaret = false
        XCTAssertEqual(guarded.decide(typing: "a", on: field), .compose)
        XCTAssertEqual(field.document, "a", "the probe already typed the key")
    }

    /// WebKit beeps at a mark that is not one ASCII letter and types nothing, so the caret
    /// stays and the field composes the key, as it did before the guard existed.
    func testANonASCIIKeyIsNotTypedByTheProbe() {
        var guarded = makeGuard()
        let field = FakeCompositionSurface.webKitPasswordField()
        XCTAssertEqual(guarded.decide(typing: "ü", on: field), .compose)
        XCTAssertEqual(field.document, "")
        XCTAssertEqual(guarded.decide(typing: "a", on: field), .typed, "asked again at the next word")
        XCTAssertEqual(field.document, "a")
    }

    /// Known limit: a field that shows the mark without reporting it, but reports its caret
    /// after the mark, reads exactly like WebKit. The probe stays marked and the next raw
    /// key replaces it, so that field loses the probed letter. No such client is known.
    func testAFieldThatHidesItsMarkButNotItsCaretIsReadAsTyped() {
        var guarded = makeGuard()
        let field = FakeCompositionSurface.unreportedMarksField()
        field.blind = false
        XCTAssertEqual(guarded.decide(typing: "a", on: field), .typed)
        XCTAssertEqual(field.shownMarkedText, "a", "the probe is left marked")
    }
}
