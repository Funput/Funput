/// How loud Funput's bundled key sounds play, as a percentage of the system volume they
/// follow (see ``KeySoundVolumeSource``).
///
/// The system input click has no volume of its own, so this does not apply to it.
public struct KeySoundVolume: Hashable, Sendable {
    /// The slider moves in steps this size, and every stored value is a multiple of it.
    public static let step = 5
    public static let silent = KeySoundVolume(percent: 0)
    public static let full = KeySoundVolume(percent: 100)
    public static let `default` = KeySoundVolume(percent: 70)

    public let percent: Int

    private init(percent: Int) {
        self.percent = percent
    }

    /// Clamps to 0...100 and rounds to the nearest ``step``.
    public static func of(_ percent: Double) -> KeySoundVolume {
        let clamped = min(max(percent, 0), 100)
        let stepped = (clamped / Double(step)).rounded() * Double(step)
        return KeySoundVolume(percent: Int(stepped))
    }

    public static func of(_ percent: Int) -> KeySoundVolume {
        of(Double(percent))
    }

    /// A fraction of the system volume; playback cannot exceed it. Loudness is heard on
    /// a roughly logarithmic scale, so a linear gain would make the top half of the
    /// slider sound the same. Squaring spreads the steps out, as Android does.
    public var gain: Float {
        let fraction = Float(percent) / 100
        return fraction * fraction
    }

    public var isSilent: Bool {
        percent == 0
    }
}

extension KeySoundVolume: Codable {
    /// Builds before the slider stored one of three levels. Each maps to the step whose
    /// gain is closest to the one it played at (0.35, 0.65 and 1), so nobody's keyboard
    /// changes loudness on update.
    private static let legacyLevels: [String: KeySoundVolume] = [
        "soft": .of(60),
        "medium": .of(80),
        "loud": .full,
    ]

    public init(from decoder: Decoder) throws {
        let container = try decoder.singleValueContainer()
        if let percent = try? container.decode(Int.self) {
            self = .of(percent)
        } else if let level = Self.legacyLevels[try container.decode(String.self)] {
            self = level
        } else {
            throw DecodingError.dataCorruptedError(in: container, debugDescription: "Unknown key sound volume")
        }
    }

    public func encode(to encoder: Encoder) throws {
        var container = encoder.singleValueContainer()
        try container.encode(percent)
    }
}
