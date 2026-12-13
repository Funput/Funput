import Foundation

/// What a picked file must be to become the key sound.
///
/// A key sound is a click: the keyboard overlaps a few presses of it, and a long file
/// would ring over the next ones. The limits match Android's.
public enum CustomKeySoundRules {
    public static let maxDurationMilliseconds = 1000
    public static let maxBytes = 2 * 1024 * 1024

    public enum Rejection: Equatable, Sendable {
        /// The file could not be opened or read.
        case unreadable
        /// The file opened but holds no audio a player can decode.
        case notAudio
        case tooLong
        case tooLarge
    }

    /// - Parameters:
    ///   - sizeBytes: nil when the file could not be read.
    ///   - duration: nil when no audio could be decoded from it.
    public static func rejection(sizeBytes: Int?, duration: TimeInterval?) -> Rejection? {
        guard let sizeBytes else { return .unreadable }
        guard sizeBytes <= maxBytes else { return .tooLarge }
        guard let duration, duration > 0 else { return .notAudio }
        guard Int((duration * 1000).rounded()) <= maxDurationMilliseconds else { return .tooLong }
        return nil
    }
}
