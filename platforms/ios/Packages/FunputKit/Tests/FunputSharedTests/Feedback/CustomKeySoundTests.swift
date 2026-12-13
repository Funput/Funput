import Foundation
import FunputShared
import Testing

struct CustomKeySoundTests {
    struct RuleCase: Sendable, CustomTestStringConvertible {
        let size: Int?
        let duration: TimeInterval?
        let expected: CustomKeySoundRules.Rejection?
        var testDescription: String { "\(String(describing: size)) B, \(String(describing: duration)) s" }
    }

    static let ruleCases: [RuleCase] = [
        RuleCase(size: nil, duration: 0.1, expected: .unreadable),
        RuleCase(size: 2 * 1024 * 1024 + 1, duration: 0.1, expected: .tooLarge),
        RuleCase(size: 2 * 1024 * 1024, duration: 0.1, expected: nil),
        RuleCase(size: 1024, duration: nil, expected: .notAudio),
        RuleCase(size: 1024, duration: 0, expected: .notAudio),
        RuleCase(size: 1024, duration: 1.0, expected: nil),
        RuleCase(size: 1024, duration: 1.001, expected: .tooLong),
        RuleCase(size: 1024, duration: 0.08, expected: nil),
    ]

    @Test("A file passes only within one second and 2 MB", arguments: ruleCases)
    func rules(_ rule: RuleCase) {
        #expect(CustomKeySoundRules.rejection(sizeBytes: rule.size, duration: rule.duration) == rule.expected)
    }

    @Test("A stored name cannot reach outside the sound directory")
    func nameStaysInside() {
        let directory = URL(fileURLWithPath: "/group/KeySounds", isDirectory: true)
        let sound = CustomKeySound(fileName: "../../secret.wav", displayName: "x")
        #expect(sound.url(in: directory).path == "/group/KeySounds/secret.wav")
    }

    @Test("The picked sound survives a round-trip with its style")
    func roundTrip() throws {
        var config = FunputConfiguration.default
        config.isKeySoundEnabled = true
        config.keySoundStyle = .custom
        config.customKeySound = CustomKeySound(fileName: "A1.wav", displayName: "click.mp3")
        let decoded = try JSONDecoder().decode(FunputConfiguration.self, from: JSONEncoder().encode(config))
        #expect(decoded == config)
    }

    @Test("A custom style without its file falls back to the system click")
    func customWithoutFile() throws {
        let json = #"{"isKeySoundEnabled":true,"keySoundStyle":"custom","schemaVersion":20}"#
        let config = try JSONDecoder().decode(FunputConfiguration.self, from: Data(json.utf8))
        #expect(config.keySoundStyle == .system)
        #expect(config.isKeySoundEnabled)
        #expect(config.schemaVersion == FunputConfiguration.currentSchemaVersion)
    }

    @Test("The plain list leaves the custom style to its own section")
    func listedStyles() {
        #expect(KeySoundStyle.listed == KeySoundStyle.allCases.filter { $0 != .custom })
    }
}
