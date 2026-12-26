import XCTest

/// Choosing the mark size from the layout page, against throwaway settings.
final class KeyHintSizeSettingsUITests: XCTestCase {
    @MainActor
    func testChoosingLargeMarks() {
        continueAfterFailure = false
        XCUIDevice.shared.orientation = .portrait
        let app = ShortcutsUITestSupport.makeApp()
        app.launch()
        let layout = app.buttons["settings.destination.layout"]
        XCTAssertTrue(layout.waitForExistence(timeout: 10))
        layout.tap()

        let row = app.buttons.matching(NSPredicate(format: "label BEGINSWITH %@", "Cỡ dấu trên phím")).firstMatch
        XCTAssertTrue(row.waitForExistence(timeout: 5))
        row.tap()
        XCTAssertTrue(app.navigationBars["Cỡ dấu trên phím"].waitForExistence(timeout: 5))
        photograph("settings-picker")

        app.buttons.matching(NSPredicate(format: "label BEGINSWITH %@", "Lớn")).firstMatch.tap()
        let updated = app.buttons.matching(
            NSPredicate(format: "label BEGINSWITH %@ AND label CONTAINS %@", "Cỡ dấu trên phím", "Lớn")
        ).firstMatch
        XCTAssertTrue(updated.waitForExistence(timeout: 5))
        photograph("settings-row")
    }

    @MainActor
    private func photograph(_ name: String) {
        let attachment = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        attachment.name = name
        attachment.lifetime = .keepAlways
        add(attachment)
    }
}
