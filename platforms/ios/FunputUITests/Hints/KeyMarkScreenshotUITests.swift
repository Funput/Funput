import XCTest

/// Photographs the marks on the real keyboard extension, one attachment per variant.
/// Run it on a device: legibility is a question for a screen, not for an assertion.
final class KeyMarkScreenshotUITests: XCTestCase {
    override func tearDownWithError() throws {
        XCUIDevice.shared.orientation = .portrait
        let cleanup = XCUIApplication()
        cleanup.launchArguments = ["-uitest-clear-configuration-override"]
        cleanup.launch()
        cleanup.terminate()
    }

    @MainActor
    func testPortrait() throws {
        for method in ["telex", "vni"] {
            for size in ["medium", "large"] {
                for appearance in ["light", "dark"] {
                    try photograph([method, size, appearance, "numberRow"])
                }
            }
        }
        try photograph(["telex", "medium", "light"])
        try photograph(["telex", "large", "light"])
    }

    /// Follows the device's own text size, so set that in iOS Settings before running.
    @MainActor
    func testFollowingIOS() throws {
        for size in ["automatic", "medium", "large"] {
            try photograph(["telex", size, "light"])
        }
    }

    @MainActor
    func testLandscape() throws {
        try photograph(["telex", "large", "light"], orientation: .landscapeLeft)
        try photograph(["vni", "large", "light"], orientation: .landscapeLeft)
    }

    @MainActor
    private func photograph(_ variant: [String], orientation: UIDeviceOrientation = .portrait) throws {
        let app = XCUIApplication()
        app.launchArguments = ["-uitest-typing-harness", "-uitest-key-hints", variant.joined(separator: ",")]
        app.launch()
        XCUIDevice.shared.orientation = orientation
        let field = app.textViews["typingHarness.field"]
        XCTAssertTrue(field.waitForExistence(timeout: 10))
        field.tap()
        XCTAssertTrue(FunputKeyboardDriver.switchToFunputKeyboard(app))

        let isLandscape = app.windows.firstMatch.frame.width > app.windows.firstMatch.frame.height
        XCTAssertEqual(isLandscape, orientation.isLandscape, "Turn off the device's rotation lock")
        let attachment = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        attachment.name = (variant + [isLandscape ? "landscape" : "portrait"]).joined(separator: "-")
        attachment.lifetime = .keepAlways
        add(attachment)
        app.terminate()
    }
}
