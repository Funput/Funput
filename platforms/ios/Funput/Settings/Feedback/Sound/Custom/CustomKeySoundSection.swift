import FunputShared
import SwiftUI
import UniformTypeIdentifiers

/// "Âm của bạn": the user's own key sound, picked from Files.
///
/// Built from the sheet's own rows, so it sits on the same Liquid Glass on iOS 26 and on
/// the same opaque card on earlier systems or with Reduce Transparency.
struct CustomKeySoundSection: View {
    private enum Row: Hashable {
        case pick
        case sound(CustomKeySound)
        case change
        case remove
    }

    @ObservedObject var model: SettingsModel
    @ObservedObject var selection: KeySoundSelection
    let requestAccess: (FullAccessFeature) -> Void
    @State private var isPicking = false
    @State private var confirmsRemoval = false

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text("Âm của bạn")
                .font(.subheadline.weight(.semibold))
                .padding(.horizontal, 14)
                .accessibilityAddTraits(.isHeader)
            FeedbackOptionStack(options: rows, row: row)
                .disabled(selection.isImporting)
            if let rejection = selection.rejection {
                Label(rejection.message, systemImage: "exclamationmark.circle")
                    .font(.footnote)
                    .foregroundStyle(.red)
                    .padding(.horizontal, 14)
                    .accessibilityIdentifier("settings.sound.custom.rejection")
            }
            Text("Chọn một âm ngắn trong máy, dài không quá 1 giây. Funput giữ một bản sao riêng, nên xoá tệp gốc vẫn dùng được.")
                .font(.footnote)
                .foregroundStyle(.secondary)
                .fixedSize(horizontal: false, vertical: true)
                .padding(.horizontal, 14)
        }
        .fileImporter(isPresented: $isPicking, allowedContentTypes: [.audio]) { result in
            guard case .success(let url) = result else { return }
            Task {
                if let feature = await selection.importSound(from: url, model: model) { requestAccess(feature) }
            }
        }
    }

    private var rows: [Row] {
        guard let sound = model.configuration.customKeySound else { return [.pick] }
        return [.sound(sound), .change, .remove]
    }

    @ViewBuilder
    private func row(_ row: Row) -> some View {
        switch row {
        case .pick:
            action("Chọn tệp âm thanh", "Một âm ngắn chọn từ máy", "waveform.badge.plus", id: "pick") { isPicking = true }
        case .sound(let sound):
            let selected = model.selectedKeySoundStyle == .custom
            FeedbackOptionRow(
                title: sound.displayName,
                summary: "Âm của bạn",
                selected: selected,
                hint: "Chọn và nghe thử âm này",
                identifier: "settings.sound.custom",
                select: { if let feature = selection.select(.custom, model: model) { requestAccess(feature) } }
            ) {
                Image(systemName: "waveform")
                    .font(.body.weight(.medium))
                    .foregroundStyle(selected ? Color.accentColor : Color.secondary)
            }
        case .change:
            action("Đổi tệp khác", "Chọn một âm khác thay cho âm này", "arrow.triangle.2.circlepath", id: "change") {
                isPicking = true
            }
        case .remove:
            // Anchored to its row, so on iOS 26 the confirmation points at what it removes.
            action("Xoá âm này", "Xoá bản sao Funput đã lưu", "trash", id: "remove", kind: .destructive) {
                confirmsRemoval = true
            }
            .confirmationDialog("Xoá âm của bạn?", isPresented: $confirmsRemoval, titleVisibility: .visible) {
                Button("Xoá âm này", role: .destructive) { selection.removeCustomSound(model: model) }
            } message: {
                Text("Funput xoá bản sao đã lưu. Nếu bàn phím đang dùng âm này, nó quay về âm Mặc định.")
            }
        }
    }

    private func action(
        _ title: String, _ summary: String, _ symbol: String, id: String,
        kind: FeedbackOptionKind = .action, perform: @escaping () -> Void
    ) -> some View {
        FeedbackOptionRow(
            title: title, summary: summary, kind: kind, hint: summary,
            identifier: "settings.sound.custom.\(id)", select: perform
        ) {
            Image(systemName: symbol)
                .font(.body.weight(.medium))
                .foregroundStyle(kind == .destructive ? Color.red : Color.accentColor)
        }
    }
}
