import Foundation

/// A key sound the user picked from their files.
///
/// Settings copies the file into the App Group, so the keyboard can read it after the
/// original is moved or deleted. Only the copy's name is stored, never a path: the
/// container's location differs between the app and the keyboard, and after a restore.
public struct CustomKeySound: Codable, Hashable, Sendable {
    public static let directoryName = "KeySounds"

    /// The copy's name inside ``directory(in:)``.
    public let fileName: String
    /// The original file's name, shown in Settings.
    public let displayName: String

    public init(fileName: String, displayName: String) {
        self.fileName = fileName
        self.displayName = displayName
    }

    /// Only the last path component counts, so a stored name can never point outside
    /// the directory.
    public func url(in directory: URL) -> URL {
        directory.appendingPathComponent((fileName as NSString).lastPathComponent, isDirectory: false)
    }

    /// Where the copies live. Nothing is created here: the keyboard only reads, and
    /// Settings creates the directory when it imports a file.
    public static func directory(in container: URL? = AppGroupDirectory.containerURL()) -> URL? {
        container?.appendingPathComponent(directoryName, isDirectory: true)
    }
}
