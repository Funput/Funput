import AudioToolbox
import Combine
import Foundation
import FunputShared
import KeyboardConfiguration
import KeyboardRenderer
import UIKit

/// Shares permission, persistence and sample playback for the sound sheet.
@MainActor
final class KeySoundSelection: ObservableObject {
    /// The system keyboard's click. `playInputClick()` is silent outside a keyboard,
    /// so the app previews the default style with the same system sound instead.
    private static let systemClick: SystemSoundID = 1104
    private let sounds = KeyboardKeySounds()
    /// Why the last picked file was refused, shown until the next pick or removal.
    @Published private(set) var rejection: CustomKeySoundRules.Rejection? {
        didSet {
            guard let rejection else { return }
            UIAccessibility.post(notification: .announcement, argument: rejection.message)
        }
    }
    @Published private(set) var isImporting = false

    func select(_ style: KeySoundStyle?, model: SettingsModel) -> FullAccessFeature? {
        if let style, !model.hasFullAccess { return .keySoundStyle(style) }
        if model.selectKeySoundStyle(style), let style {
            preview(style, configuration: model.configuration)
        }
        return nil
    }

    /// Saves without a preview: the slider already sampled each step on the way.
    func select(_ volume: KeySoundVolume, model: SettingsModel) {
        model.selectKeySoundVolume(volume)
    }

    /// Plays the selected style at a volume the slider has not saved yet.
    func sample(_ volume: KeySoundVolume, model: SettingsModel) {
        guard let style = model.selectedKeySoundStyle else { return }
        preview(style, volume: volume, configuration: model.configuration)
    }

    func select(_ source: KeySoundVolumeSource, model: SettingsModel) {
        guard model.selectKeySoundVolumeSource(source), let style = model.selectedKeySoundStyle else { return }
        preview(style, configuration: model.configuration)
    }

    /// Copies, checks and selects a picked file, then plays it once. Returns the Full
    /// Access prompt to show when the keyboard cannot play it yet.
    func importSound(from url: URL, model: SettingsModel) async -> FullAccessFeature? {
        rejection = nil
        guard let directory = AppGroupDirectory.prepare(
            named: CustomKeySound.directoryName,
            excludedFromBackup: false
        ) else {
            rejection = .unreadable
            return nil
        }
        let importer = CustomKeySoundImporter(directory: directory)
        isImporting = true
        let outcome = await Task.detached(priority: .userInitiated) { importer.importSound(from: url) }.value
        isImporting = false
        switch outcome {
        case .rejected(let reason):
            rejection = reason
            return nil
        case .imported(let sound):
            guard model.selectCustomKeySound(sound) else {
                importer.removeUnreferenced(keeping: model.configuration.customKeySound)
                return nil
            }
            importer.removeUnreferenced(keeping: sound)
            guard model.hasFullAccess else { return .keySoundStyle(.custom) }
            preview(.custom, configuration: model.configuration)
            return nil
        }
    }

    func removeCustomSound(model: SettingsModel) {
        rejection = nil
        guard model.removeCustomKeySound(), let directory = CustomKeySound.directory() else { return }
        CustomKeySoundImporter(directory: directory).removeUnreferenced(keeping: nil)
    }

    private func preview(_ style: KeySoundStyle, volume: KeySoundVolume? = nil, configuration: FunputConfiguration) {
        let recording = KeyboardPresentationFactory.customKeySoundURL(for: configuration)
        guard let asset = KeySoundAsset(style: style, recording: recording) else {
            AudioServicesPlaySystemSound(Self.systemClick)
            return
        }
        sounds.play(
            .key,
            asset: asset,
            volume: volume ?? configuration.keySoundVolume,
            source: configuration.keySoundVolumeSource
        )
    }
}
