import SwiftUI

/// Advanced Telex's bracket switch: `[` → `ơ` and `]` → `ư`, or brackets for writing code
/// and markdown. Only shown while Advanced Telex is the input method, since no other
/// method reads the keys as vowels.
struct BracketVowelsSection: View {
    @Environment(AppSettings.self) private var settings

    var body: some View {
        @Bindable var settings = settings

        Section("Telex nâng cao") {
            SettingsRow(
                title: "Gõ [ ra ơ, ] ra ư",
                subtitle: "Tắt khi cần dấu ngoặc để viết code hay markdown, w đầu từ vẫn ra ư",
                systemImage: "curlybraces"
            ) {
                Toggle("Gõ [ ra ơ, ] ra ư", isOn: $settings.bracketVowels)
                    .labelsHidden()
                    .toggleStyle(.switch)
                    .tint(Theme.accent)
            }
        }
    }
}

#Preview {
    Form { BracketVowelsSection() }
        .formStyle(.grouped)
        .environment(AppSettings.shared)
        .frame(width: 560)
}
