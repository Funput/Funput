import FunputShared

extension SettingsModel {
    /// Saves the picked sound and, with Full Access, selects it in the same write, so the
    /// keyboard never reads the custom style without its file. Without Full Access the
    /// sound is kept and the Full Access prompt selects it.
    @discardableResult
    func selectCustomKeySound(_ sound: CustomKeySound) -> Bool {
        let selects = hasFullAccess
        update {
            $0.customKeySound = sound
            guard selects else { return }
            $0.isKeySoundEnabled = true
            $0.keySoundStyle = .custom
        }
        return configuration.customKeySound == sound
    }

    /// Forgets the sound. A keyboard playing it goes back to the system click; one set to
    /// another style keeps it.
    @discardableResult
    func removeCustomKeySound() -> Bool {
        update {
            $0.customKeySound = nil
            if $0.keySoundStyle == .custom { $0.keySoundStyle = .system }
        }
        return configuration.customKeySound == nil
    }
}
