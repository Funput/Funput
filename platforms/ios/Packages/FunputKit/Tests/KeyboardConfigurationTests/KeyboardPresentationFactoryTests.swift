#if canImport(UIKit)
import Testing
import UIKit
import FunputShared
import KeyboardLayout
import ThemeSchema
import ThemeRuntime
@testable import KeyboardConfiguration

@MainActor
struct KeyboardPresentationFactoryTests {
    @Test("Selected theme resolves into the presentation")
    func selectedThemeResolves() {
        var config = FunputConfiguration.default
        config.selectedThemeID = "app.funput.theme.midnight"
        let presentation = KeyboardPresentationFactory.make(from: config)
        #expect(presentation.theme == resolved(.midnight))
        #expect(presentation.blendsSystemEdge)
    }

    @Test("Unknown theme id falls back to the bundled default")
    func unknownThemeFallsBack() {
        var config = FunputConfiguration.default
        config.selectedThemeID = "does.not.exist"
        let presentation = KeyboardPresentationFactory.make(from: config)
        #expect(presentation.theme == resolved(BundledThemes.default))
        #expect(!presentation.blendsSystemEdge)
    }

    @Test("Configuration flags map onto the presentation")
    func flagsMap() {
        var config = FunputConfiguration.default
        config.language = .english
        config.isHapticFeedbackEnabled = false
        config.hapticFeedbackStrength = .strong
        config.showsKeyPreviews = false
        config.heightScale = 1.2
        let presentation = KeyboardPresentationFactory.make(from: config)
        #expect(presentation.language == .english)
        #expect(!presentation.isHapticFeedbackEnabled)
        #expect(presentation.hapticFeedbackStrength == .strong)
        #expect(!presentation.showsKeyPreviews)
        #expect(presentation.sizing.heightScale == 1.2)
    }

    @Test("Default configuration produces 100 percent keyboard height")
    func defaultKeyboardHeight() {
        #expect(KeyboardPresentationFactory.make(from: .default).sizing.heightScale == 1)
    }

    @Test("Default configuration id matches the default bundled theme")
    func defaultThemeIdMatchesBundled() {
        #expect(FunputConfiguration.defaultThemeID == BundledThemes.default.id)
        #expect(!KeyboardPresentationFactory.make(from: .default).blendsSystemEdge)
    }

    @Test("Custom geometry maps into presentation sizing")
    func customGeometryMapsToSizing() {
        var custom = CustomKeyboardTheme(baseTheme: .classicLight)
        custom.theme.geometry = ThemeGeometry(
            keycapHeightScale: 0.86,
            horizontalPadding: 14,
            horizontalGap: 3,
            verticalGap: 11
        )
        var config = FunputConfiguration.default
        config.selectedThemeID = custom.id

        let presentation = KeyboardPresentationFactory.make(
            from: config,
            catalog: ThemeCatalog(customThemes: [custom])
        )
        #expect(presentation.sizing.horizontalPadding == 14)
        #expect(presentation.sizing.horizontalGap == 3)
        #expect(presentation.sizing.verticalGap == 11)
        #expect(presentation.theme.keycapHeightScale == 0.86)
    }

    @Test("Custom image theme keeps its asset in the first presentation")
    func customImageTheme() {
        var custom = CustomKeyboardTheme(baseTheme: .classicLight)
        custom.theme.backgroundEffects = ThemeBackgroundEffects(
            mode: .image,
            image: ThemeBackgroundImage(assetID: "activation-image")
        )
        var config = FunputConfiguration.default
        config.selectedThemeID = custom.id

        let presentation = KeyboardPresentationFactory.make(
            from: config,
            catalog: ThemeCatalog(customThemes: [custom])
        )
        #expect(presentation.theme.backgroundEffects.mode == .image)
        #expect(presentation.theme.backgroundEffects.image?.assetID == "activation-image")
    }

    @Test("A custom sound resolves only while its file exists")
    func customSoundNeedsItsFile() throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        var config = FunputConfiguration.default
        config.keySoundStyle = .custom
        config.customKeySound = CustomKeySound(fileName: "a1.wav", displayName: "click.mp3")
        #expect(KeyboardPresentationFactory.customKeySoundURL(for: config, in: directory) == nil)
        try Data([1]).write(to: directory.appendingPathComponent("a1.wav"))
        #expect(KeyboardPresentationFactory.customKeySoundURL(for: config, in: directory)?.lastPathComponent == "a1.wav")
    }

    @Test("System key sizing ignores the height setting and the theme's gaps")
    func systemSizingOverridesThemeAndScale() {
        var custom = CustomKeyboardTheme(baseTheme: .classicLight)
        custom.theme.geometry.horizontalGap = 14
        var config = FunputConfiguration.default
        config.selectedThemeID = custom.id
        config.heightScale = 1.2
        config.keySizing = .system

        let sizing = KeyboardPresentationFactory.make(
            from: config,
            catalog: ThemeCatalog(customThemes: [custom])
        ).sizing
        #expect(sizing == .system)
        #expect(sizing.heightScale == 1)
    }

    /// Stored configuration is decoded as written, and a height of zero is a
    /// keyboard the user cannot see.
    @Test("A stored height outside the supported range is brought back into it", arguments: [
        (0.0, 0.85), (-3.0, 0.85), (9.0, 1.2), (Double.nan, 1.0), (Double.infinity, 1.0), (0.9, 0.9),
    ])
    func heightScaleIsClamped(stored: Double, expected: Double) {
        var config = FunputConfiguration.default
        config.heightScale = stored
        let sizing = KeyboardPresentationFactory.make(from: config).sizing
        #expect(sizing.heightScale == CGFloat(expected))
    }

    private func resolved(_ theme: KeyboardTheme) -> ResolvedTheme {
        ThemeRuntime.resolve(
            theme,
            context: ThemeResolveContext(reduceTransparency: UIAccessibility.isReduceTransparencyEnabled)
        )
    }
}
#endif
