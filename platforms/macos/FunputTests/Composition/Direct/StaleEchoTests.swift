import XCTest
@testable import Funput

/// A client that goes on reporting the document as it was before a rewrite (Claude desktop
/// 18.35363) still gets the next tone or shape mark, and nothing else is loosened: a read
/// that differs from the remembered one in any way drops the word as before.
@MainActor
final class StaleEchoTests: XCTestCase {
    private func echoingSurface(_ document: String = "ra ") -> FakeCompositionSurface {
        let surface = FakeCompositionSurface(document: document)
        surface.echoesBeforeRewrite = true
        return surface
    }

    /// Shows each step in turn and returns what each one came to.
    private func outcomes(
        _ steps: [String],
        with presenter: inout DirectPresenter,
        on surface: FakeCompositionSurface
    ) -> [CompositionOutcome] {
        steps.map { presenter.show($0, on: surface) }
    }

    // MARK: - The rule itself

    private let echo = StaleEcho(selection: NSRange(location: 21, length: 0), text: "roi")

    func testTheSameReadAgainMatches() {
        XCTAssertTrue(echo.matches(selection: NSRange(location: 21, length: 0), text: "roi", shownLength: 3))
    }

    func testAnotherCaretOrAnotherTextDoesNotMatch() {
        XCTAssertFalse(echo.matches(selection: NSRange(location: 22, length: 0), text: "roi", shownLength: 3))
        XCTAssertFalse(echo.matches(selection: NSRange(location: 21, length: 1), text: "roi", shownLength: 3))
        XCTAssertFalse(echo.matches(selection: NSRange(location: 21, length: 0), text: "rai", shownLength: 3))
        XCTAssertFalse(echo.matches(selection: NSRange(location: 21, length: 0), text: nil, shownLength: 3))
    }

    func testAWordThatChangedLengthDoesNotMatch() {
        XCTAssertFalse(echo.matches(selection: NSRange(location: 21, length: 0), text: "roi", shownLength: 4))
        XCTAssertFalse(echo.matches(selection: NSRange(location: 21, length: 0), text: "roi", shownLength: 2))
    }

    func testAReadWithASuggestionSelectedIsNeverRepeated() {
        // The first rewrite replaced the suggestion; the same range could now cover real text.
        let selection = NSRange(location: 5, length: 4)
        let suggested = StaleEcho(selection: selection, text: "tieng")
        XCTAssertFalse(suggested.matches(selection: selection, text: "tieng", shownLength: 5))
    }

    // MARK: - Through the presenter

    func testASecondMarkLandsOnAClientStillShowingTheOldWord() {
        // VNI `roi62`: the trace that found the bug ended in `rôi2`.
        let surface = echoingSurface("x ra ")
        var presenter = DirectPresenter()
        let results = outcomes(["r", "ro", "roi", "rôi", "rồi"], with: &presenter, on: surface)
        XCTAssertEqual(surface.document, "x ra rồi")
        XCTAssertEqual(results.suffix(2), [.rewritten, .shown], "a stale read is no proof of the client")
        XCTAssertEqual(surface.calls.last, .insert("ồi", NSRange(location: 6, length: 2)))
        XCTAssertEqual(presenter.shown, "rồi")
    }

    func testEveryFurtherMarkLandsWhileTheClientStaysStale() {
        let surface = echoingSurface()
        var presenter = DirectPresenter()
        let results = outcomes(["l", "lo", "loi", "lôi", "lỗi", "lội"], with: &presenter, on: surface)
        XCTAssertEqual(surface.document, "ra lội")
        XCTAssertEqual(results.suffix(3), [.rewritten, .shown, .shown])
    }

    func testTelexShapeThenToneLands() {
        // `toos`: the second `o` rewrites to `tô`, the tone rewrites again at once.
        let surface = echoingSurface()
        var presenter = DirectPresenter()
        let results = outcomes(["t", "to", "tô", "tố"], with: &presenter, on: surface)
        XCTAssertEqual(surface.document, "ra tố")
        XCTAssertEqual(results.suffix(2), [.rewritten, .shown])
    }

    func testAPlainLetterRefreshesTheClientAndTheNormalPathReturns() {
        let surface = echoingSurface()
        var presenter = DirectPresenter()
        let results = outcomes(["d", "đ", "đo", "đoc", "đọc"], with: &presenter, on: surface)
        XCTAssertEqual(surface.document, "ra đọc")
        XCTAssertEqual(results, [.shown, .rewritten, .shown, .shown, .rewritten])
    }

    func testAStrokeALetterThenTwoMarks() {
        let surface = echoingSurface()
        var presenter = DirectPresenter()
        let results = outcomes(["D", "Đ", "Đe", "Đê", "Để"], with: &presenter, on: surface)
        XCTAssertEqual(surface.document, "ra Để")
        XCTAssertEqual(results, [.shown, .rewritten, .shown, .rewritten, .shown])
    }

    func testARealDocumentHoldingTheOldWordAgainEndsAsTheIntendedWord() {
        // Undo of the first rewrite: the same caret and text as before, truthfully this time.
        let surface = FakeCompositionSurface(document: "x ")
        var presenter = DirectPresenter()
        _ = outcomes(["r", "ro", "roi", "rôi"], with: &presenter, on: surface)
        surface.replaceDocument("x roi")
        XCTAssertEqual(presenter.show("rồi", on: surface), .shown)
        XCTAssertEqual(surface.document, "x rồi")
    }

    func testOtherTextOrAnotherCaretStillDropsTheWord() {
        for changed in ["x rai", "xx roi", "x roi "] {
            let surface = FakeCompositionSurface(document: "x ")
            var presenter = DirectPresenter()
            _ = outcomes(["r", "ro", "roi", "rôi"], with: &presenter, on: surface)
            surface.replaceDocument(changed)
            XCTAssertEqual(presenter.show("rồi", on: surface), .dropped, changed)
            XCTAssertEqual(surface.document, changed)
        }
    }

    func testAWordThatChangedLengthIsDroppedOnAStaleClient() {
        // A shortcut expanded through a rewrite, then asked to change again.
        let surface = echoingSurface("ghi chu ")
        var presenter = DirectPresenter()
        let results = outcomes(["v", "vn", "Việt Nam", "Việt Nâm"], with: &presenter, on: surface)
        XCTAssertEqual(results.suffix(2), [.rewritten, .dropped])
        XCTAssertEqual(surface.document, "ghi chu Việt Nam")
    }

    func testAFieldThatTakesTypedTextAwayIsRefusedBeforeTheEchoIsTried() {
        // A caret at 1 is Google Docs' (#710), however well the read matches the last one.
        let surface = echoingSurface("")
        var presenter = DirectPresenter()
        let results = outcomes(["a", "â", "ấ"], with: &presenter, on: surface)
        XCTAssertEqual(results, [.shown, .rewritten, .unsupported])
        XCTAssertEqual(surface.document, "â")
    }

    func testABlindClientIsStillDropped() {
        let surface = echoingSurface("")
        surface.blind = true
        var presenter = DirectPresenter()
        XCTAssertEqual(outcomes(["t", "ti", "tì"], with: &presenter, on: surface).last, .dropped)
    }

    func testBackspaceForgetsTheEcho() {
        let surface = echoingSurface()
        var presenter = DirectPresenter()
        _ = outcomes(["r", "ro", "roi", "rôi"], with: &presenter, on: surface)
        XCTAssertFalse(presenter.backspace(to: "rô", on: surface))
        surface.deleteBackward()
        XCTAssertEqual(presenter.show("rồ", on: surface), .dropped)
        XCTAssertEqual(surface.document, "ra rô")
    }

    func testReopeningAWordForgetsTheEcho() {
        // Same caret, same old text, same length: only forgetting the echo stops this write.
        let surface = echoingSurface()
        var presenter = DirectPresenter()
        _ = outcomes(["r", "ro", "roi", "rôi"], with: &presenter, on: surface)
        XCTAssertFalse(presenter.reopen("rôi", replacing: NSRange(location: 3, length: 4), on: surface))
        XCTAssertEqual(presenter.show("rồi", on: surface), .dropped)
        XCTAssertEqual(surface.document, "ra rôi")
    }

    // MARK: - Through the session

    func testTheSessionKeepsTheWordThroughAStaleRewrite() {
        var session = CompositionSession(directEnabled: { true }, clicks: { 0 }, memory: ProvenClients())
        let surface = echoingSurface("x ")
        for word in ["r", "ro", "roi", "rôi", "rồi"] {
            XCTAssertTrue(session.show(word, on: surface), word)
        }
        session.commit("rồi", boundary: " ", on: surface)
        XCTAssertEqual(surface.document, "x rồi ")
        XCTAssertEqual(surface.calls.filter { if case .mark = $0 { true } else { false } }, [])
    }
}
