# Telex nâng cao (Full Telex)

## Trạng thái

V5 đã hiện thực core/engine và C FFI/JNI. macOS, Windows, Linux, iOS và Android
đều expose UI, persistence và selection cho mode này.
Tên hiển thị là **Telex nâng cao**; tên kỹ thuật là `TelexAdvanced` và giá trị cấu
hình ổn định là `telex_advanced`.

## Mục tiêu

Telex nâng cao kế thừa toàn bộ hành vi của Telex hiện tại và chỉ bổ sung các phím
tắt của Full Telex. Đây là mode riêng do người dùng chủ động chọn; Telex hiện tại
không đổi behavior.

Hai mode dùng chung một composition pipeline. Không sao chép validation, đặt dấu,
Flip, restore hay các resolver đã có.

## Hành vi kế thừa

Telex nâng cao phải giữ nguyên toàn bộ tính năng Telex V1–V3:

- Telex chuẩn: tone, `z`, `aa/ee/oo`, `aw/ow/uw`, `dd`.
- Free-position `aa/ee/oo`, tone convergence và non-adjacent revert.
- Chuẩn hóa `ươ/ưa/ưu` và Vietnamese-first sau onset. Deferred `w` **sau onset**
  là ngoại lệ — xem "Leading `w` và deferred `w`" bên dưới.
- Hội tụ bounded multi-intent `w + dd`.
- Traditional/Modern tone placement.
- Spell check, smart/eager restore, raw keys, Flip và sticky Latin.
- Giữ case, auto-capitalize, shortcut và xử lý word boundary hiện tại.

Mọi regression test của Telex hiện tại phải chạy lại cho Telex nâng cao.

## Phần mở rộng Full Telex

| Phím | Kết quả | Ví dụ |
|---|---|---|
| `]` | `ư` | `t]` → `tư` |
| `[` | `ơ` | `m[` → `mơ` |
| `w` khi âm tiết chưa có nguyên âm | `ư` | `w` → `ư`, `wf` → `ừ`, `th` + `w` → `thư` |

Cặp `]`/`[` theo đúng engine UniKey (`TelexMethodMapping` trong x-unikey, cũng là
engine của UniKey Windows) và OpenKey — thứ người dùng đã quen tay: gõ `][` ra `ươ`.
Trang hướng dẫn UniKey in ngược (`[` → `ư`, `]` → `ơ`); cách gán đó thực ra là của
bàn phím MS Vietnamese (`MsViMethodMapping`). Funput theo engine, không theo trang
hướng dẫn.

Các phím mới phải kết hợp với pipeline hiện tại:

```text
tr][ngf  → trường
ng][if   → người
wngf     → ừng
```

`[` và `]` tạo trực tiếp vowel đã có shape; chúng không phải pending modifier.
Tone nhập sau đó vẫn dùng quy tắc Traditional/Modern hiện tại.

`W` ở đầu từ tạo `Ư`. Auto-capitalize áp dụng như với mọi chữ cái đầu từ. V5 chưa
gán behavior cho `{` và `}`; hai phím này tiếp tục là ký tự literal cho đến khi có
quyết định sản phẩm riêng.

Nhấn `w` lần hai dùng semantics revert hiện có: `w → ư`, `ww → w`. Revert giữ lại
onset đứng trước, nên `sww → sw` và `thww → thw`; Latin run vẫn escape được.
Nhấn `[`/`]` lần hai cũng revert như vậy: `[[ → [`, `]] → ]`, giữ onset
(`m[[ → m[`, `t]] → t]`). Chỉ revert khi `ơ`/`ư` vừa tạo chưa mang dấu thanh.
Raw keystrokes phải luôn được giữ để Flip khôi phục chính xác input ban đầu.

### Leading `w` và deferred `w`

`w` là phím `ư` ở **mọi vị trí âm tiết chưa có nguyên âm**, không chỉ ở ký tự đầu:
`thw` → `thư`, `nhwng` → `nhưng`, `thwongf` → `thường`, `ngwoif` → `người`.

Âm đầu `gi` cũng tính là chưa có nguyên âm: chữ `i` của nó là âm đệm, không phải
nguyên âm chính (`giữ` = `gi` + `ư`). Nên `giwx` → `giữ`, `giwax` → `giữa`,
`giwongf` → `giường`. Dấu thanh gõ trước (`gixw`, `gix]`) được dời sang nguyên âm
mới ngay khi phím tắt tạo ra nó. `gin` + `w` không đổi — ở đó `i` là nguyên âm chính.

Hệ quả: `w` sau onset không còn là deferred `w` (pending horn chờ nguyên âm phía
sau) trong Telex nâng cao. Telex thường **không đổi**.

Vần `ươ` — nhóm lớn nhất — vẫn về đích nhờ chuẩn hoá `ưu` (mục kế tiếp):

| Input | Telex | Telex nâng cao |
|---|---|---|
| `thw` | `thw` | `thư` |
| `thwongf` | `thờng` | `thường` |
| `nhwng` | `nhwng` | `nhưng` |
| `giwx` | `giwx` | `giữ` |
| `trwuongf` | `trường` | `trường` |
| `dwduocj` | `được` | `được` |
| `cwon` | `cơn` | `cươn` |
| `lwams` | `lắm` | `lứam` |
| `giwof` | `giờ` | `giwof` (`giuờ` khi đang gõ) |

Chênh lệch còn lại chỉ xảy ra khi `w` gõ **ngay sau onset** và nhắm tới trần/móc
của một nguyên âm phía sau **không** thuộc cặp `uo`: `cwon`, `lwams`, `nwux`,
`gwiux`, `giwof`, `giwatj`. Đây là ambiguity không gỡ được — `lưa`/`cưa`/`giữa` là
âm tiết hợp lệ, nên không phân biệt được với `lắm`/`cơn`/`giặt`. Các từ này vẫn gõ
được ở mọi vị trí tự do khác (`conw`, `lamws`, `nuwx`, `giowf`, `giatwj`), bằng
shortcut (`gi[f`) và bằng cách gõ canonical.

Riêng `giwof` kết thúc trên vần mở `uơ` (`giuờ`). Vần này chỉ đứng sau ∅, `h`, `kh`, `th`
(`thuở`, `huơ`, `khuơ`, `uở`), nên ranh giới từ trả lại phím thô `giwof` thay vì để lại một
chữ không có thật. Cùng luật đó sửa `twos` → `tuớ` (#661): Telex nâng cao đọc `tw` là `tư`, và
`tưo` + `s` từng thành `tuớ`. Giờ nó về `twos`.

`q` được loại khỏi luật: không có âm tiết `qư`, nên `w` sau `q` đứng một mình vẫn
là trần thường (`qwuangj` → `quặng`).

### Chuẩn hoá `ưu` + nguyên âm

`ưu` là vần đóng. Kiểm chứng trên Viet74K (73.901 mục): 658 từ chứa `ưu`, **không
từ nào** có ký tự nào đi sau. Nên một nguyên âm đến sau `ưu` chứng tỏ chữ `u` chưa
bao giờ thuộc vần — nó là keystroke thừa còn lại khi phím móc đã tự tạo ra `ư`.

Bỏ chữ `u` đó rồi trả âm tiết về cho horn compound thông thường:

```text
trưu + o  →  trưo  →  trươ  →  trường
```

Luật này nằm ở `uo_horn` nên dùng chung cho mọi cách tạo ra `ư` sớm: leading `w`
của Telex nâng cao (`trwuongf`), shortcut `]` (`tr]uongf`) và `7` của VNI
(`tru7uong2`). Nó đồng thời sửa một lỗi có sẵn: shortcut `ư` rồi `uong` trước đây
ra `trừuong`.

## So sánh hai mode

| Input | Telex | Telex nâng cao |
|---|---|---|
| `w` | `w` | `ư` |
| `wf` | `wf` | `ừ` |
| `t]` | `t]` | `tư` |
| `m[` | `m[` | `mơ` |
| `tr][ngf` | literal/restore hiện tại | `trường` |

Telex hiện tại tiếp tục là lựa chọn an toàn hơn khi nhập tiếng Anh hoặc code. Trong
Telex nâng cao, Flip là escape chính thức cho collision; người dùng cũng có thể đổi
mode hoặc tắt bộ gõ để nhập nhiều ký tự literal.

## Kiến trúc

### Rust core

- Bổ sung profile/method `TelexAdvanced`, dùng lại classifier và transform của
  `Telex`.
- Chỉ nhánh khác biệt cho leading `w`, `[` và `]`.
- Không thêm dictionary, replay toàn bộ raw keys hoặc arbitrary intent list.
- Fast path của Telex/VNI hiện tại không được đi qua nhánh Full Telex mới.

### Engine

Engine vẫn là nơi quản lý raw keys, Flip, restore và diff. Cần thay đổi engine vì
`[` và `]` hiện là ASCII punctuation/word boundary. Chỉ trong `TelexAdvanced`, hai
phím này phải được chuyển vào composition pipeline; trong Telex/VNI chúng vẫn là
boundary như trước.

Việc đổi mode phải clear composition đang dở để không trộn semantics của hai mode.

### FFI và JNI

Mode mới dùng mapping ổn định qua biên platform:

- Rust: thêm `InputMethod::TelexAdvanced` theo thay đổi API có phối hợp.
- C FFI: giữ `0 = Telex`, `1 = VNI`, thêm `2 = TelexAdvanced`; macOS và Linux dùng ID `2`.
- JNI: giữ cùng mapping `0/1/2`; Android truyền Telex nâng cao bằng ID `2`.
- Giá trị không nhận diện vẫn fallback về Telex để tương thích ngược.
- Công tắc `bracket_vowels` mặc định bật. Tắt thì `[`/`]` là dấu ngoặc, `w` vẫn ra `ư`.
  C FFI đặt bằng `funput_set_bracket_vowels`; shell tự xét ranh giới từ thì hỏi
  `funput_composes_bracket` thay vì tự chép luật theo mode.

Không cần thêm state riêng nếu enum `InputMethod` vẫn vừa layout hiện tại; phải kiểm
chứng lại `size_of::<Engine>()` và ABI tests.

### Platform

Platform không tự hiện thực quy tắc gõ. macOS, Windows, Linux và iOS hiển thị
**Telex**, **Telex nâng cao**, **VNI** theo thứ tự đó và persist `telex_advanced`.
macOS, iOS và hai backend Linux (Fcitx5/IBus) truyền mode qua C FFI; Windows dùng
trực tiếp Rust engine.

Công tắc `bracketVowels` ("Gõ [ ra ơ, ] ra ư") có trên Windows, macOS và Linux, chỉ
hiện khi đang chọn Telex nâng cao. Ở cả ba, ranh giới từ hỏi engine
(`composes_bracket`) thay vì tự chép luật. iOS và Android chưa có công tắc này.

Android hiển thị cùng thứ tự, persist `telex_advanced` và route `[`/`]` vào
composition chỉ trong mode này. Khi một consumer không hỗ trợ đọc
`telex_advanced`, nó phải giữ input method hiện tại thay vì ép về một method khác.

Config interchange mở rộng `preferences.inputMethod` thành:

```text
"telex" | "telex_advanced" | "vni"
```

## Acceptance

- Telex và VNI không thay đổi output, diff, restore hoặc boundary behavior.
- Telex nâng cao pass toàn bộ suite Telex V1–V3 và matrix Full Telex ở trên.
- Flip hai chiều và sticky Latin hoạt động với leading `w`, `[` và `]`.
- Word boundary không mang composition sang từ kế tiếp.
- Core, engine và FFI common-path không chậm quá 3% so với baseline trước V5.
- Viet74K đạt 100% với cả Telex canonical và Full Telex shortcut encoding.
- Không nới allocation budget hiện tại; kiểm tra lại kích thước Engine và ABI.
- Core, engine, C FFI và JNI dùng cùng behavior và wire mapping; mọi platform đã
  tích hợp selection.

## Ngoài phạm vi V5

- Deferred tone hoặc arbitrary free-order của V4.
- `{` → `Ơ`, `}` → `Ư` (bản viết hoa của `[`/`]` trong UniKey).
- Dictionary, prediction, autocorrect hoặc ambiguity scoring.
- Thay đổi mặc định của người dùng Telex hiện tại.

## Tham chiếu tương thích

- [UniKey engine — `TelexMethodMapping`](https://github.com/fcitx/fcitx5-unikey/blob/master/unikey/inputproc.cpp)
  (engine gốc x-unikey; [unikey.org/source](https://www.unikey.org/source.html) xác nhận
  UniKey Windows dùng cùng engine)
- [OpenKey — xử lý `[`/`]`](https://github.com/tuyenvm/OpenKey/blob/master/Sources/OpenKey/engine/Engine.cpp)
- [UniKey Manual — bảng phím Telex](https://www.unikey.org/support/ukmanual.html)
  (in ngược cặp `[`/`]` so với engine)
- [UniKey 4.6 RC2 — phân biệt Simple Telex](https://www.unikey.org/version_4_6_2.html)
