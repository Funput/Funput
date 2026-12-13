import AudioToolbox
import Combine
import FunputShared
import KeyboardRenderer

/// Shares permission, persistence and sample playback for the sound sheet.
@MainActor
final class KeySoundSelection: ObservableObject {
    /// The system keyboard's click. `playInputClick()` is silent outside a keyboard,
    /// so the app previews the default style with the same system sound instead.
    private static let systemClick: SystemSoundID = 1104
    private let sounds = KeyboardKeySounds()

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

    private func preview(_ style: KeySoundStyle, volume: KeySoundVolume? = nil, configuration: FunputConfiguration) {
        guard style != .system else {
            AudioServicesPlaySystemSound(Self.systemClick)
            return
        }
        sounds.play(
            .key,
            style: style,
            volume: volume ?? configuration.keySoundVolume,
            source: configuration.keySoundVolumeSource
        )
    }
}
