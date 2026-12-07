import XCTest
@testable import Funput

/// Advanced Telex's bracket switch: the setting, the config file, typing through the
/// real engine, and the word-boundary question the input controller asks.
@MainActor
final class BracketVowelsTests: XCTestCase {
    private func makeSettings() -> (AppSettings, String) {
        let suiteName = "app.funput.tests.\(UUID().uuidString)"
        return (AppSettings(defaults: UserDefaults(suiteName: suiteName)!), suiteName)
    }

    private func composer(_ method: InputMethod = .telexAdvanced, brackets: Bool) -> FunputComposer {
        let composer = FunputComposer()
        composer.apply(.init(inputMethod: method, toneStyle: .modern, bracketVowels: brackets))
        return composer
    }

    /// The app text after typing `keys`, rebuilt from the engine's instructions.
    private func typed(_ keys: String, brackets: Bool) -> String {
        let composer = composer(brackets: brackets)
        var text = ""
        for key in keys.unicodeScalars {
            let result = composer.process(key)
            if result.action == UInt8(ACTION_NONE) {
                text.unicodeScalars.append(key)
            } else {
                text.removeLast(Int(result.backspace))
                text += FunputComposer.output(of: result)
            }
        }
        return text
    }

    func testOnByDefaultAndSnapshotCarriesTheChoice() {
        let (settings, suite) = makeSettings()
        defer { UserDefaults().removePersistentDomain(forName: suite) }
        XCTAssertTrue(settings.bracketVowels)
        XCTAssertTrue(ComposerConfiguration(settings: settings).bracketVowels)

        settings.bracketVowels = false
        XCTAssertFalse(ComposerConfiguration(settings: settings).bracketVowels)
        let reloaded = AppSettings(defaults: UserDefaults(suiteName: suite)!)
        XCTAssertFalse(reloaded.bracketVowels, "persists across launches")
    }

    func testOffSurvivesExportAndImport() throws {
        let (source, sourceSuite) = makeSettings()
        defer { UserDefaults().removePersistentDomain(forName: sourceSuite) }
        source.bracketVowels = false
        let data = try source.exportData()

        let (destination, destinationSuite) = makeSettings()
        defer { UserDefaults().removePersistentDomain(forName: destinationSuite) }
        try destination.importData(data)
        XCTAssertFalse(destination.bracketVowels)
    }

    func testAFileWithoutTheFieldLeavesTheLocalChoiceAlone() throws {
        let (settings, suite) = makeSettings()
        defer { UserDefaults().removePersistentDomain(forName: suite) }
        settings.bracketVowels = false
        let legacy = """
        { "schema": "app.funput.config", "version": 1,
          "preferences": { "inputMethod": "telex_advanced" } }
        """
        try settings.importData(Data(legacy.utf8))
        XCTAssertFalse(settings.bracketVowels)
    }

    func testOffKeepsBracketsLiteralAndWStillMakesU() {
        XCTAssertEqual(typed("tr[ thw ", brackets: true), "trơ thư ")
        XCTAssertEqual(typed("tr[ thw ", brackets: false), "tr[ thư ")
    }

    /// The controller sends a key to `commitBoundary` exactly when this says so, so it
    /// has to agree with the engine for every method and both switch positions.
    func testWordBoundaryFollowsTheMethodAndTheSwitch() {
        for method in InputMethod.allCases {
            for brackets in [true, false] {
                let composer = composer(method, brackets: brackets)
                let vowels = method == .telexAdvanced && brackets
                let label = "\(method) \(brackets)"
                XCTAssertEqual(composer.isWordBoundary("["), !vowels, label)
                XCTAssertEqual(composer.isWordBoundary("]"), !vowels, label)
                XCTAssertTrue(composer.isWordBoundary(" "), label)
                XCTAssertTrue(composer.isWordBoundary("."), label)
                XCTAssertFalse(composer.isWordBoundary("a"), label)
                XCTAssertFalse(composer.isWordBoundary("ơ"), label)
            }
        }
    }

    /// With the switch off a bracket is punctuation, so it must end the word like any
    /// other: a gõ tắt right before it still expands.
    func testBracketEndsAShortcutWhenOff() {
        let composer = composer(brackets: false)
        composer.addShortcut(trigger: "vn", expansion: "Việt Nam")
        _ = composer.process("v")
        _ = composer.process("n")
        XCTAssertTrue(composer.isWordBoundary("["))
        XCTAssertEqual(composer.endWord(with: "["), "Việt Nam")
    }

    func testFlippingTheSwitchDropsTheOpenWord() {
        let composer = composer(brackets: true)
        _ = composer.process("t")
        _ = composer.process("]")
        XCTAssertEqual(composer.buffer(), "tư")
        composer.apply(.init(inputMethod: .telexAdvanced, toneStyle: .modern, bracketVowels: false))
        XCTAssertEqual(composer.buffer(), "")
    }
}
