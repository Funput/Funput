#if canImport(UIKit)
import Foundation
import FunputShared
import KeyboardLayout
import Testing
@testable import KeyboardRenderer

/// Records what the keyboard asked to play, which a test bundle has no audio session for.
@MainActor
final class SoundSpy: KeyboardSoundPlaying {
    struct Played: Equatable {
        let kind: KeySoundKind
        let asset: KeySoundAsset?
        let volume: KeySoundVolume
        var source: KeySoundVolumeSource = .media
    }

    private(set) var prepared: [KeySoundAsset] = []
    private(set) var played: [Played] = []
    private(set) var releases = 0

    func prepare(asset: KeySoundAsset?, volume: KeySoundVolume, source: KeySoundVolumeSource) {
        if let asset { prepared.append(asset) }
    }

    func play(_ kind: KeySoundKind, asset: KeySoundAsset?, volume: KeySoundVolume, source: KeySoundVolumeSource) {
        played.append(Played(kind: kind, asset: asset, volume: volume, source: source))
    }

    func release() { releases += 1 }
}

@MainActor
struct KeyboardKeySoundTests {
    @Test("Roles split into the system keyboard's three sounds", arguments: [
        (KeyRole.character, KeySoundKind.key), (.vniModifier, .key), (.punctuation, .key),
        (.backspace, .delete),
        (.space, .modifier), (.shift, .modifier), (.enter, .modifier), (.symbols, .modifier),
        (.globe, .modifier), (.capsLock, .modifier),
    ])
    func roleMapping(role: KeyRole, kind: KeySoundKind) {
        #expect(KeySoundKind(role: role) == kind)
    }

    @Test("A press plays its role's sound in the chosen style and volume")
    func pressPlaysSelection() {
        let subject = GestureTestSubject(key: KeySpec(id: "delete", label: "", role: .backspace))
        subject.soundStyle = .wood
        subject.soundVolume = .full
        subject.begin()
        #expect(subject.sounds.played == [SoundSpy.Played(kind: .delete, asset: .bundled(.wood), volume: .full)])
        #expect(subject.sounds.prepared.contains(.bundled(.wood)))
    }

    @Test("A press follows the chosen system volume")
    func pressFollowsVolumeSource() {
        let subject = GestureTestSubject(key: KeySpec(id: "a", label: "a", role: .character))
        subject.soundStyle = .marimba
        subject.soundVolumeSource = .ringer
        subject.begin()
        #expect(subject.sounds.played == [SoundSpy.Played(kind: .key, asset: .bundled(.marimba), volume: .default, source: .ringer)])
    }

    @Test("Off neither loads nor plays a sound")
    func offIsSilent() {
        let subject = GestureTestSubject(key: KeySpec(id: "a", label: "a", role: .character))
        subject.begin()
        #expect(subject.sounds.played.isEmpty)
        #expect(subject.sounds.prepared.isEmpty)
    }

    @Test("Placeholder keys make no sound")
    func placeholderIsSilent() {
        let subject = GestureTestSubject(key: KeySpec(id: "empty", label: "", role: .placeholder))
        subject.soundStyle = .system
        subject.begin()
        #expect(subject.sounds.played.isEmpty)
    }

    @Test("Suggestions play the key sound with the current settings")
    func suggestionSound() {
        let subject = GestureTestSubject(key: KeySpec(id: "a", label: "a", role: .character))
        subject.soundStyle = .bubble
        subject.soundVolume = .of(40)
        subject.controller.performSuggestionFeedback(presentation: subject.presentation)
        #expect(subject.sounds.played == [SoundSpy.Played(kind: .key, asset: .bundled(.bubble), volume: .of(40))])
    }

    @Test("A custom style plays the picked file, and falls back to the system click without one")
    func customStyle() {
        let file = URL(fileURLWithPath: "/tmp/sound.wav")
        let subject = GestureTestSubject(key: KeySpec(id: "a", label: "a", role: .character))
        subject.soundStyle = .custom
        subject.customSoundURL = file
        subject.begin()
        #expect(subject.sounds.played == [SoundSpy.Played(kind: .key, asset: .recorded(file), volume: .default)])
        #expect(KeySoundAsset(style: .custom, recording: nil) == nil)
        #expect(KeySoundAsset.recorded(file).url(for: .delete) == file)
    }

    @Test("Every bundled style ships all three sounds")
    func bundledResources() {
        for style in KeySoundStyle.listed where style != .system {
            for kind in KeySoundKind.allCases {
                #expect(KeySoundAsset.bundled(style).url(for: kind) != nil, "\(style)-\(kind)")
            }
        }
    }

}
#endif
