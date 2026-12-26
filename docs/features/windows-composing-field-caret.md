# Windows: ô Nội dung gõ tắt bỏ qua vị trí con trỏ

> **Trạng thái:** đã sửa (PR #734), chưa thử tay trên Windows. Bộ ghép biết vị trí con trỏ, chuyển vào `funput-desktop` ([field/](../../crates/funput-desktop/src/field)) để test được ngoài Windows.

Nguồn: issue #582 (Windows), mục "Báo lỗi": trong bảng gõ tắt, không thêm hay xóa được ký tự ở giữa ô Nội dung, bôi đen cũng không được, con trỏ luôn nhảy về cuối.

## Phạm vi

- Chỉ ô **Nội dung** trong bảng gõ tắt của Settings trên Windows ([content.slint](../../platforms/windows/ui/pages/shortcuts/editor/content.slint)). Đây là chỗ duy nhất dùng `ComposingInput`.
- Ô **Chữ tắt** là `LineEdit` thường, không bị.
- macOS và Linux dùng ô nhập của hệ thống, không bị.

## Nguyên nhân

Settings là cửa sổ của chính Funput, hook toàn cục bỏ qua nó (`FOREGROUND_IS_FUNPUT`) và winit cũng bỏ qua phím giả lập. Vì vậy ô Nội dung tự ghép tiếng Việt: `ComposingInput` (nay là [composing_text.slint](../../platforms/windows/ui/overlays/composing_text.slint)) gửi từng phím qua global `Compose` tới `FieldComposer` ([compose.rs](../../platforms/windows/src/ui/compose.rs)).

`FieldComposer` coi nội dung ô là `committed` (phần đã xong) + `engine.buffer()` (từ đang gõ), luôn ở **cuối**. Nó không biết con trỏ ở đâu:

| Thao tác | Code hiện tại | Hậu quả |
|---|---|---|
| Gõ một phím | `self.text = Compose.key(...)` dựng lại cả nội dung, rồi `set-selection-offsets(1000000, 1000000)` | Chữ thêm vào cuối, con trỏ nhảy về cuối |
| Backspace | `committed.pop()` hoặc `engine.on_backspace()`, rồi đẩy con trỏ về cuối | Xóa ký tự cuối, không phải ký tự trước con trỏ |
| Gõ đè vùng bôi đen | Vùng chọn không được xét | Vùng chọn còn nguyên, chữ thêm vào cuối |
| Click chuột vào giữa | Không có sự kiện nào báo cho bộ ghép | Phím kế tiếp vẫn ghép ở cuối |
| Mũi tên, Home, End, Delete | `Compose.reset(text)` rồi để `TextInput` tự xử lý | Con trỏ di chuyển được, nhưng phím gõ tiếp vẫn ghép ở cuối |

Ctrl+X, Ctrl+V, Ctrl+Z, Ctrl+Y gọi API của `TextInput` nên đúng vị trí, rồi `reset` lại, nên chúng không bị lỗi.

## Hướng sửa (đã chọn)

Đổi mô hình của `FieldComposer` thành **phần trước con trỏ + từ đang gõ + phần sau con trỏ**.

1. **Kiểm tra lại trước mỗi phím.** `ComposingInput` gửi kèm nội dung, `cursor-position-byte-offset` và `anchor-position-byte-offset` thật của `TextInput`. Nếu khác chỗ bộ ghép đang nghĩ (click, kéo chọn, mũi tên, Shift+mũi tên, Ctrl+Z…) thì dựng lại trạng thái từ nội dung và con trỏ thật. Một chỗ kiểm tra này bắt được mọi kiểu di chuyển con trỏ, không cần sự kiện riêng cho từng kiểu.
2. **Có vùng chọn thì xóa vùng chọn trước**, rồi ghép phím tại chỗ đó. Phím là ranh giới từ (khoảng trắng, dấu câu) cũng thay vùng chọn.
3. **Backspace:** có vùng chọn thì xóa vùng chọn. Không có thì lùi từ đang gõ nếu đang gõ dở, hoặc xóa một ký tự ngay trước con trỏ.
4. **Trả về nội dung mới và vị trí con trỏ mới** (ngay sau từ đang gõ). `ComposingInput` đặt con trỏ đúng chỗ đó thay cho `1000000`.
5. **Mở lại từ ngay trước con trỏ** bằng `Engine::adopt` khi dựng lại trạng thái, để đặt con trỏ sau `cơm` rồi gõ `f` thì ra `cờm`, giống cách gõ ngoài app. `adopt` từ chối thì gõ như một từ mới.

Global `Compose` đổi chữ ký cho phù hợp, ví dụ `key(text, cursor, anchor, typed) -> { text, cursor }` và tương tự cho `backspace`. `reset` lúc focus giữ nguyên ý nghĩa.

### Chỗ cần cẩn thận

- Slint tính vị trí bằng **byte UTF-8**. Chữ tiếng Việt có dấu chiếm 2 đến 3 byte. Mọi phép cắt phải theo byte và phải rơi đúng ranh giới ký tự (`is_char_boundary`), nếu không sẽ panic. Vị trí lệch ranh giới (không nên xảy ra) thì làm tròn về ranh giới gần nhất phía trước thay vì panic.
- `cursor` có thể nhỏ hơn `anchor` (chọn ngược từ phải sang trái). Luôn lấy `min` và `max`.
- `smart_restore` vẫn tắt trong ô này như hiện nay.

### Đã làm

- `FieldComposer` nằm ở `funput-desktop/src/field/`: `mod.rs` (gõ phím, Backspace), `sync.rs` (dựng lại mô hình khi ô khác cái bộ ghép đã trả về), `view.rs` (`FieldView` và kẹp offset). Bản cũ trong `platforms/windows/src/ui/compose.rs` đã xóa.
- Global `Compose`: `key(text, cursor, anchor, typed) -> FieldEdit`, `backspace(text, cursor, anchor) -> FieldEdit`, `reset()`. `FieldEdit.accepted` là `false` với phím không phải chữ (Shift, phím F): `TextInput` tự xử lý, nên giữ Shift để chọn không còn làm mất vùng chọn.
- `reset()` chỉ nạp lại cài đặt và đánh dấu cần đọc lại ô. Phím gõ kế tiếp dựng mô hình từ nội dung và con trỏ thật, nên click, mũi tên, Ctrl+Z, dán đều không cần xử lý riêng.
- `cursor-position-byte-offset` và `anchor-position-byte-offset` là property "internal" của Slint, có trong bản 1.17.1 đang khóa. Kiểm tra lại khi nâng Slint.

### Về sau

Trang Gõ tắt mới thay `ComposingInput` bằng `ComposingText`, dùng chung cho ô tìm, ô chữ tắt và ô nội dung nhiều dòng. Hoàn tác trong ô (Ctrl+Z, Ctrl+Y) do `FieldUndo` ([field/undo.rs](../../crates/funput-desktop/src/field/undo.rs)) lo: hoàn tác của `TextInput` phát lại theo vị trí và có thể panic sau khi bộ ghép đổi chữ.

### Không chọn

Chỉ ghép khi con trỏ ở cuối và không có vùng chọn, còn lại để `TextInput` tự chèn ký tự thô. Sửa được chuyện con trỏ nhảy, nhưng gõ ở giữa không có dấu. Với ô chứa nội dung tiếng Việt thì chưa đủ.

## Kiểm thử

- `crates/funput-desktop/tests/field.rs` (chạy được trên mọi máy, giả lập `TextInput`):
  - gõ ở giữa, gõ ở đầu;
  - gõ đè vùng chọn, chọn xuôi và chọn ngược;
  - Backspace ở giữa, Backspace xóa vùng chọn;
  - con trỏ đổi chỗ giữa hai phím (giả lập click) thì phím sau ghép ở chỗ mới;
  - chữ có dấu quanh con trỏ: cắt đúng ranh giới byte;
  - mở lại từ trước con trỏ (`cơm` + `f` → `cờm`), và từ không mở lại được (`hello` + `s` → `hellos`).
- Thử tay trên Windows: click chuột, kéo chọn, Shift+mũi tên, Ctrl+Shift+mũi tên, Home/End, Delete, Ctrl+Z/Y, dán đè vùng chọn.
