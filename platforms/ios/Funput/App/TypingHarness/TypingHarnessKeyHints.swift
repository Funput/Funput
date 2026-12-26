#if DEBUG
import Foundation
import FunputShared
import KeyboardLayout

/// Dresses the harness keyboard for a look at the marks printed on its keys.
///
/// `-uitest-key-hints telex,large,dark,numberRow` picks an input method, a mark size, an
/// appearance and whether the number row shows. Words that name none of these are ignored.
enum TypingHarnessKeyHints {
    static let launchArgument = "-uitest-key-hints"

    static func apply(to configuration: inout FunputConfiguration) {
        guard let words = UserDefaults.standard.string(forKey: String(launchArgument.dropFirst())) else { return }
        for word in words.split(separator: ",").map(String.init) {
            if let method = KeyboardInputMethod(rawValue: word) { configuration.inputMethod = method }
            if let size = KeyHintSize(rawValue: word) { configuration.keyHintSize = size }
            if let appearance = KeyboardAppearanceOption(rawValue: word) {
                configuration.keyboardAppearance = appearance
            }
            if word == "numberRow" { configuration.showsNumberRow = true }
        }
    }
}
#endif
