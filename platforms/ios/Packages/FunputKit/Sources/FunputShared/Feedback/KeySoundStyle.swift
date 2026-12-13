/// The sound a keypress makes, remembered independently of its on/off switch.
///
/// `system` is the iOS input click, which follows the system's own keyboard sound
/// setting and volume. `custom` plays the file the user picked (see ``CustomKeySound``).
/// The others are Funput's bundled sounds.
public enum KeySoundStyle: String, Codable, CaseIterable, Hashable, Sendable {
    case system
    case mechanical
    case wood
    case bubble
    case typewriter
    case marimba
    case custom

    /// The styles offered as a plain choice. `custom` needs a file first, so it has a
    /// section of its own.
    public static var listed: [KeySoundStyle] {
        allCases.filter { $0 != .custom }
    }
}
