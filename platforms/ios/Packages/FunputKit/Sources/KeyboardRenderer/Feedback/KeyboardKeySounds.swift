#if canImport(UIKit)
import FunputShared
import UIKit

/// Lets a test observe key sounds without an audio session.
@MainActor
protocol KeyboardSoundPlaying {
    /// Loads a sound ahead of the first press. Cheap once it is loaded. `nil` is the
    /// system click, which needs no loading.
    func prepare(asset: KeySoundAsset?, volume: KeySoundVolume, source: KeySoundVolumeSource)
    func play(_ kind: KeySoundKind, asset: KeySoundAsset?, volume: KeySoundVolume, source: KeySoundVolumeSource)
    /// Lets go of what was loaded. The next `prepare` or `play` loads it again.
    func release()
}

/// The same key sounds in the keyboard and the containing app's settings.
@MainActor
public final class KeyboardKeySounds: KeyboardSoundPlaying {
    private struct Prepared: Equatable {
        let asset: KeySoundAsset
        let volume: KeySoundVolume
        let source: KeySoundVolumeSource
    }

    private lazy var pool = KeySoundPlayerPool()
    private lazy var systemSounds = KeySystemSoundBank()
    /// Prepare runs on every touch, so only a new choice reaches the audio queue.
    private var prepared: Prepared?

    public init() {}

    public func prepare(asset: KeySoundAsset?, volume: KeySoundVolume, source: KeySoundVolumeSource) {
        guard let asset, !volume.isSilent else { return }
        let choice = Prepared(asset: asset, volume: volume, source: source)
        guard choice != prepared else { return }
        prepared = choice
        switch source {
        case .media: pool.load(asset)
        case .ringer: systemSounds.load(asset, volume: volume)
        }
    }

    /// Players and an active audio session are only worth holding while the keyboard
    /// can be typed on. Registered system sounds stay: they live in the sound server,
    /// not here, and never touch the session.
    public func release() {
        prepared = nil
        pool.unload()
    }

    /// The system click (`nil`) goes through `playInputClick()`, which only sounds while an
    /// input view that adopts `UIInputViewAudioFeedback` is on screen. It keeps its own
    /// volume, so the slider's 0% silences only Funput's sounds.
    public func play(_ kind: KeySoundKind, asset: KeySoundAsset?, volume: KeySoundVolume, source: KeySoundVolumeSource) {
        guard let asset else {
            UIDevice.current.playInputClick()
            return
        }
        guard !volume.isSilent else { return }
        switch source {
        case .media: pool.play(kind, asset: asset, gain: volume.gain)
        case .ringer: systemSounds.play(kind, asset: asset, volume: volume)
        }
    }
}
#endif
