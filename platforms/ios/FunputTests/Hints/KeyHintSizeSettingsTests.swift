import Foundation
import FunputShared
import KeyboardConfiguration
import KeyboardLayout
import KeyboardRenderer
import Testing
import UIKit
@testable import Funput

@MainActor
@Suite("Key hint size setting")
struct KeyHintSizeSettingsTests {
    @Test("Following iOS turns large only once the reader asked for larger text")
    func automaticThreshold() {
        for category in [UIContentSizeCategory.unspecified, .small, .large, .extraLarge] {
            #expect(!KeyHintSize.automatic.drawsLargeMarks(at: category))
        }
        for category in [UIContentSizeCategory.extraExtraLarge, .accessibilityMedium] {
            #expect(KeyHintSize.automatic.drawsLargeMarks(at: category))
        }
        #expect(!KeyHintSize.medium.drawsLargeMarks(at: .accessibilityLarge))
        #expect(KeyHintSize.large.drawsLargeMarks(at: .small))
    }

    @Test("Choosing a size saves it and reaches the keyboard")
    func choosingASize() throws {
        let store = SettingsTestStore(configuration: .default)
        let model = SettingsModel(store: store, bootstrap: KeyboardBootstrapTestStore())
        #expect(model.configuration.keyHintSize == .automatic)

        let large = try #require(
            SettingsPicker.keyHintSize.choices(model: model).first { $0.id == KeyHintSize.large.rawValue }
        )
        large.select()

        #expect(store.configuration.keyHintSize == .large)
        #expect(KeyboardPresentationFactory.make(from: store.configuration).keyHintSize == .large)
    }

    @Test("A configuration from an earlier or newer build keeps every other setting")
    func tolerantDecoding() throws {
        for payload in [
            #"{"heightScale":1.1,"schemaVersion":21}"#,
            #"{"heightScale":1.1,"keyHintSize":"enormous","schemaVersion":99}"#,
        ] {
            let decoded = try JSONDecoder().decode(FunputConfiguration.self, from: Data(payload.utf8))
            #expect(decoded.keyHintSize == .automatic)
            #expect(decoded.heightScale == 1.1)
        }
        var configuration = FunputConfiguration.default
        configuration.keyHintSize = .large
        let data = try JSONEncoder().encode(configuration)
        #expect(try JSONDecoder().decode(FunputConfiguration.self, from: data) == configuration)
    }
}
