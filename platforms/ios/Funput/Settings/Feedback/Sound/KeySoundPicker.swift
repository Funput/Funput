import FunputShared
import SwiftUI

struct KeySoundPicker: View {
    let selection: KeySoundStyle?
    let select: () -> Void

    var body: some View {
        Button(action: select) {
            SettingsRowLabel(
                title: "Âm thanh khi gõ",
                summary: "Chọn kiểu âm và độ to khi chạm phím.",
                systemImage: "speaker.wave.2",
                value: selection?.settingsTitle ?? "Tắt"
            )
        }
        .buttonStyle(.plain)
        .accessibilityLabel("Âm thanh khi gõ, \(selection?.settingsTitle ?? "Tắt")")
        .accessibilityHint("Chạm hai lần để thay đổi")
        .accessibilityIdentifier("settings.sound")
    }
}

extension KeySoundStyle {
    var settingsTitle: String {
        switch self {
        case .system: "Mặc định"
        case .mechanical: "Phím cơ"
        case .wood: "Gỗ"
        case .bubble: "Bong bóng"
        case .typewriter: "Máy chữ"
        case .marimba: "Marimba"
        case .custom: "Âm của bạn"
        }
    }

    var settingsSummary: String {
        switch self {
        case .system: "Tiếng click của iOS"
        case .mechanical: "Lách cách như bàn phím cơ"
        case .wood: "Trầm và ấm như gõ lên gỗ"
        case .bubble: "Tròn và vui tai"
        case .typewriter: "Tách tách như máy chữ cổ"
        case .marimba: "Mỗi phím một nốt nhạc gỗ ngắn"
        case .custom: "Một âm ngắn chọn từ máy"
        }
    }

    var settingsSymbol: String {
        switch self {
        case .system: "speaker.wave.2"
        case .mechanical: "keyboard"
        case .wood: "cube"
        case .bubble: "bubbles.and.sparkles"
        case .typewriter: "doc.plaintext"
        case .marimba: "music.note"
        case .custom: "waveform"
        }
    }
}

extension CustomKeySoundRules.Rejection {
    var message: String {
        switch self {
        case .unreadable: "Không mở được tệp này. Hãy thử chọn lại."
        case .notAudio: "Tệp này không phải âm thanh mà máy phát được."
        case .tooLong: "Âm này dài hơn 1 giây. Hãy chọn một âm ngắn hơn."
        case .tooLarge: "Tệp này lớn hơn 2 MB. Hãy chọn một âm ngắn hơn."
        }
    }
}
