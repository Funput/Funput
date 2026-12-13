#if canImport(UIKit)
import Foundation
import FunputShared

/// Where a key sound's samples come from: one of Funput's bundled styles, or the file
/// the user picked. Players are loaded per asset, so picking another file, which gets
/// a new name, loads it afresh.
public enum KeySoundAsset: Hashable, Sendable {
    case bundled(KeySoundStyle)
    /// One file for every key, already converted to PCM WAV by Settings.
    case recorded(URL)

    /// `nil` for the system click, which plays through UIKit instead, and for a custom
    /// style whose file is missing.
    public init?(style: KeySoundStyle, recording: URL?) {
        switch style {
        case .system:
            return nil
        case .custom:
            guard let recording else { return nil }
            self = .recorded(recording)
        case .mechanical, .wood, .bubble, .typewriter, .marimba:
            self = .bundled(style)
        }
    }

    func url(for kind: KeySoundKind) -> URL? {
        switch self {
        case .bundled(let style):
            Bundle.module.url(forResource: "\(style.rawValue)-\(kind.rawValue)", withExtension: "wav")
        case .recorded(let url):
            url
        }
    }

    /// For logs: never the user's file name.
    var logName: String {
        switch self {
        case .bundled(let style): style.rawValue
        case .recorded: "custom"
        }
    }
}

extension KeyboardPresentation {
    /// What a press plays; `nil` is the system click.
    public var keySoundAsset: KeySoundAsset? {
        KeySoundAsset(style: keySoundStyle, recording: customKeySoundURL)
    }
}
#endif
