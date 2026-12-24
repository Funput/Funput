# Gõ tắt: viết hoa khi bung và sửa chữ tắt sau ranh giới

Thiết kế cho các góp ý về gõ tắt trong issue #582 (Windows) và #782. Bốn thay đổi, ba mục đầu đã chốt và đã làm:

1. `Ct` chỉ viết hoa chữ đầu, phần còn lại giữ nguyên như đã lưu.
2. Desktop có Backspace hoàn tác gõ tắt như Android và iOS.
3. Chữ tắt gõ nhầm sửa được bằng Backspace sau khi đã qua ranh giới.
4. `BBh` (lỡ giữ Shift) bung như `Bbh`, và bảng gõ tắt báo chữ tắt trùng. Đã làm; giao diện báo trùng mới có Windows. macOS, Linux, Android, iOS làm sau, khi bản Windows đã thử tay và chạy ổn.

Các góp ý khác trong issue được bàn riêng: chữ dính dấu câu (`abc.vn`) và chữ tắt có ký hiệu (`;ct`) ở [shortcut-glued-words.md](shortcut-glued-words.md); file `.txt` ở [shortcut-file-sync.md](shortcut-file-sync.md) (chưa chốt); Ctrl để hủy ở [ctrl-seal-word.md](ctrl-seal-word.md); phím kích hoạt Enter/Tab ở [shortcut-trigger-keys.md](shortcut-trigger-keys.md); lỗi ô nhập trong bảng gõ tắt ở [windows-composing-field-caret.md](windows-composing-field-caret.md); cách đặt dấu mới ở [implied-circumflex-confirm.md](implied-circumflex-confirm.md).

## 1. Viết hoa khi bung

Trạng thái: đã làm (PR #699).

### Hiện trạng

`classify_case` + `apply_shortcut_case` trong [shortcut.rs](../../crates/funput-engine/src/compose/boundary/shortcut.rs), khi bật "Tự nhận diện hoa/thường":

| Gõ | Hiện tại | `ct` → `cơm tấm Sài Gòn` | `tp` → `TP. HCM` |
|---|---|---|---|
| `ct` | giữ nguyên | cơm tấm Sài Gòn | TP. HCM |
| `Ct` | hoa đầu mọi từ, phần còn lại của mỗi từ hạ thường | Cơm Tấm Sài Gòn | Tp. Hcm |
| `CT` | hoa toàn bộ | CƠM TẤM SÀI GÒN | TP. HCM |

Dòng giữa đè lên cách viết người dùng đã lưu: `TP. HCM` thành `Tp. Hcm`, `công ty TNHH` thành `Công Ty Tnhh`. Gõ thường thì tôn trọng bảng, viết hoa một chữ lại không.

### Quyết định

Quy tắc mới: **chỉ nâng lên hoa, không bao giờ hạ cách viết đã lưu.**

| Gõ | Mới | `ct` → `cơm tấm Sài Gòn` | `tp` → `TP. HCM` |
|---|---|---|---|
| `ct` | giữ nguyên | cơm tấm Sài Gòn | TP. HCM |
| `Ct` | hoa chữ cái đầu tiên, phần sau giữ nguyên | Cơm tấm Sài Gòn | TP. HCM |
| `CT` | hoa toàn bộ | CƠM TẤM SÀI GÒN | TP. HCM |

Lý do:

- Viết hoa chữ đầu gần như luôn là để mở câu. Chữ nào cần hoa (tên riêng, viết tắt) người dùng đã lưu sẵn hoa trong bảng (`vn` → `Việt Nam`).
- Giống Unikey, nên người chuyển sang không bị bất ngờ.
- Chữ tắt một ký tự (`K` → `Không`) cho kết quả như cũ.

Không còn cách nhanh để ra "Hoa Đầu Mọi Từ". Trường hợp này hiếm, và lưu sẵn dạng đó trong bảng là đủ. Không thêm công tắc. Đề xuất ban đầu của user (`CTsg` cho từng mức hoa) đã được chính user rút lại, không làm.

### Engine

- `ShortcutCase::Title` đổi nghĩa: viết hoa **chữ cái đầu tiên** của nội dung (bỏ qua ký tự đứng trước không phải chữ cái hay chữ số, ví dụ `(`; gặp chữ số thì giữ nguyên), phần còn lại giữ nguyên từng ký tự. Dùng `to_uppercase` cho chữ đó để `đ` → `Đ`, `ệ` → `Ệ` đúng.
- `classify_case` không đổi: `Ct` và `C` vẫn là `Title`, `CT` vẫn là `Upper`, `cT` vẫn rơi về khớp chính xác.
- Câu mô tả công tắc ("Gõ vn, Vn hay VN đều bung và nội dung tự viết hoa theo") vẫn đúng, không cần sửa trên nền tảng nào.
- Đổi trong engine nên áp dụng cho mọi nền tảng cùng lúc. Ghi rõ trong release note vì người đang quen kiểu cũ sẽ thấy khác.

### Chữ tắt lưu bằng chữ hoa (#740)

Trước đây chữ gõ được hạ về chữ thường rồi mới tra, còn khoá trong bảng giữ nguyên, nên `TP` → `Thành phố` không bung với `TP`, `Tp` lẫn `tp`. Quy tắc "chỉ nâng, không hạ" giờ áp dụng cho cả cách viết khoá: khoá lưu thế nào là mức gốc, chỉ nâng khi gõ hoa hơn khoá (`Lower < Title < Upper`).

| Bảng | Gõ | Ra |
|---|---|---|
| `TP` → `Thành phố` | `TP`, `Tp`, `tp` | Thành phố |
| `Hn` → `Hà Nội` | `HN` | HÀ NỘI |
| `tp` → `thành phố` | `Tp`, `TP` | Thành phố, THÀNH PHỐ (như cũ) |

- Bảng không đổi khoá người dùng lưu. `ShortcutTable` ([shortcut/table.rs](../../crates/funput-engine/src/compose/boundary/shortcut/table.rs)) giữ bảng gốc cùng `CaseIndex` ([shortcut/index.rs](../../crates/funput-engine/src/compose/boundary/shortcut/index.rs)): chữ thường → khoá lưu dạng `Title`/`Upper`. Chỉ mục cập nhật lúc thêm, xoá, nên tra cứu lúc gõ không duyệt bảng và không cấp phát thêm.
- Thứ tự tra: đúng chữ đã gõ, rồi dạng chữ thường, rồi khoá lưu chữ hoa qua chỉ mục. Bảng có cả `tp` và `TP` thì mỗi khoá trả đúng cách gõ của nó, `Tp` rơi về `tp`.
- Hai khoá hoa trùng sau khi hạ (`Tp`, `TP`): chỉ mục giữ khoá gần chữ thường hơn; xoá khoá đó thì khoá còn lại thế chỗ.
- Khoá hoa xen kẽ (`iOS`) vẫn chỉ khớp nguyên văn. Mở lại chữ tắt sau Backspace (`starts_a_trigger`) đi cùng đường tra nên `T`, `t` đều mở lại được khi bảng có `TP`.
- Chỉ mục nằm sau `Option<Box<_>>`, nên `size_of::<Engine>()` tăng 192 → 200.

### Kiểm thử

Test cũ trong `crates/funput-engine/tests/words/shortcut.rs` đổi kỳ vọng theo quy tắc mới:

- `title_case_trigger_capitalizes_the_first_letter` (tên cũ `title_case_trigger_expands_to_title_case`): `Vn` với `việt nam` → `Việt nam`.
- `title_case_leaves_the_rest_of_a_multi_word_expansion_as_stored` (tên cũ `title_case_capitalizes_every_word_in_a_multi_word_expansion`): `Kg` → `Không có gì`.
- `single_uppercase_letter_trigger_capitalizes_rather_than_shouts`: `V` → `Việt nam`.
- `smart_case_keeps_a_stored_acronym_as_stored` thay cho `smart_case_off_keeps_the_expansion_verbatim`: `Tp` → `TP. HCM`.
- `english_mode_expansion_follows_smart_case`: `Vn` → `Việt nam`.

Test mới, cũng trong file đó:

- `title_case_keeps_capitals_stored_mid_expansion`: `ct`/`Ct` với `cơm tấm Sài Gòn`.
- `title_case_skips_leading_punctuation`: `(việt nam)` → `(Việt nam)`.
- `title_case_leaves_an_expansion_opening_with_a_digit_alone`: `3 con mèo` giữ nguyên.
- `title_case_uppercases_a_leading_dd`: `Dc` với `được` → `Được`.
- `title_case_touches_only_the_first_sentence_of_an_expansion`: `ok. cảm ơn\nnhé` → `Ok. cảm ơn\nnhé`.

Ngoài engine, các test đang khẳng định hành vi cũ cũng đổi theo: `crates/funput-ffi/tests/round_trip.rs`, `crates/funput-desktop/src/shell/tests.rs` (`Tp` → `TP. HCM`), `ImeShortcutInstrumentedTest.kt` trên Android, `ShortcutInputTests.swift` và `ShortcutKeyboardUITests.swift` trên iOS (`Vn` → `Việt nam`).

## 2. Backspace hoàn tác gõ tắt trên desktop

Trạng thái: đã làm trên Windows (PR #733), macOS và Linux (#737). Hoàn tác sau khi đã gõ thêm rồi xóa lùi về (#782 mục 1): Windows và macOS, xem [shortcut-undo.md](shortcut-undo.md).

### Hiện trạng

Engine đã có hoàn tác ([shortcut-undo.md](shortcut-undo.md), PR #631): Backspace ngay sau khi bung trả lại chữ tắt kèm ký tự ranh giới, và bỏ qua chữ tắt đó một lần. Android và iOS đã nối. macOS, Windows, Linux chưa nối, vì thiết kế cũ cho rằng không có chip `↩` thì người dùng không biết Backspace sẽ lấy lại cả cụm.

Trên Windows, Backspace sau khi bung hiện chỉ xóa dấu cách rồi mở lại từ cuối của phần đã bung (`Việt Nam␣` → ⌫ → `f` → `Việt Nàm`).

### Quyết định

- **Bật trên desktop, không có công tắc.** Hành vi giống hệt Android: Backspace ngay sau khi bung thì hoàn tác. Người dùng xin đúng điều này, và trên Android cũng không ai phải nhìn chip mới dùng được.
- **Giữ ký tự ranh giới.** `ct␣` → `cơm tấm␣` → ⌫ → `ct␣`, không phải `ct`. Ý nghĩa của cú hoàn tác là "tôi muốn đúng `ct`", nên gõ tiếp được ngay. Muốn sửa `ct` thì Backspace thêm một lần (xem mục 3). Mọi nền tảng giống nhau.
- **Đánh đổi chấp nhận:** mất cách sửa dấu chữ cuối của phần đã bung bằng một Backspace. Giờ phải ⌫ hai lần (hoàn tác, xóa dấu cách) hoặc sửa tay.

Cập nhật [shortcut-undo.md](shortcut-undo.md) khi làm: bỏ dòng "macOS, Windows và Linux chưa có chip nên chưa dùng tính năng này", thêm mục desktop.

### Nối vào từng nền tảng

Hệ thống chủ phải biết chắc phần đã bung vẫn nằm ngay trước con trỏ **trước** khi hỏi engine, vì hỏi là tiêu nhịp.

- **Windows** (hook + inject, [funput-desktop](../../crates/funput-desktop)): ở nhánh Backspace, nếu `has_shortcut_undo()` và `CommittedTail` kết thúc bằng `shortcut_undo_written()` thì nuốt phím, gọi `undo_shortcut()`, inject kết quả. Cập nhật `CommittedTail` theo kết quả để mục 3 vẫn đúng. Mọi sự kiện đã gọi `CommittedTail::clear` (click, phím mũi tên, đổi focus, đổi EN/VI) cũng gọi `dismiss_shortcut_undo()`.
- **Linux non-preedit** ([backspace.cpp](../../platforms/linux/common/compose/composer/nonpreedit/backspace.cpp)): cùng cách, kiểm tra bằng surrounding text nếu có, không có thì dựa vào bóng chữ đã ghi như Windows.
- **Linux preedit (fcitx5, ibus) và macOS:** phần đã bung đã được commit. Kiểm tra bằng văn bản trước con trỏ khi client cung cấp, không có thì không hoàn tác (Backspace xóa như thường). Chi tiết chốt khi làm từng nền tảng.

### Kiểm thử

`crates/funput-desktop/tests/` thêm ca kiểu `Shell`: bung rồi ⌫ ra `ct␣`; ⌫ lần hai xóa dấu cách; gõ phím khác rồi ⌫ thì xóa như thường; click (flush) rồi ⌫ thì xóa như thường. `an_expansion_reopens_its_last_word` được thay bằng `backspace_right_after_an_expansion_undoes_it`; thêm ca smart case (`Vn␣` ⌫ → `Vn␣`), ca nội dung bung dài hơn bóng chữ, và các ca qua `ShellState` ở cả chế độ tiếng Anh. Thử tay trên Windows thật, gồm Firefox, Chrome, Word, Zalo.

## 3. Sửa chữ tắt gõ nhầm sau ranh giới

Trạng thái: đã làm (PR #702).

### Hiện trạng

Bảng có `ctsg` → `cơm tấm Sài Gòn`.

- `ctss` ⌫ `g␣`: bung đúng, vì từ chưa kết thúc.
- `ctss␣` ⌫ ⌫ `g␣`: không bung, ra `ctsg␣`.

Nguyên nhân lúc đó: Backspace lùi vào một từ đã xong thì từ đó được mở lại bằng `Engine::adopt` ([editing.rs](../../crates/funput-engine/src/engine/editing.rs)), và cửa cũ chỉ nhận âm tiết tiếng Việt (`is_reopenable_syllable`). `ctss` và `cts` không phải âm tiết nên không được mở lại, `g` thành một từ mới chỉ gồm `g`. Giờ, khi tiếng Việt đang bật, `adopt` nhận mọi từ, nên `cts` được mở lại và `g` hoàn thành chữ tắt.

Unikey vẫn bung được, kể cả khi người dùng đã gõ dài phía sau rồi xóa lùi về.

### Quyết định

Khi tiếng Việt đang bật, `adopt` nhận mọi từ, kể cả khi gõ tắt tắt: `cts` vẫn được mở lại, Space không bung. Chữ tắt đúng thì bung như trước (`cts` rồi `g` rồi Space ra `cơm tấm Sài Gòn`, `ctsgx␣` ⌫⌫ về `ctsg` vẫn bung). Ở chế độ tiếng Anh, chỉ nhận phần đầu một chữ tắt, và chỉ khi bật "Gõ tắt cả khi ở chế độ tiếng Anh".

- Bung chữ tắt vẫn theo quy tắc hoa/thường (`starts_a_trigger` trong [shortcut.rs](../../crates/funput-engine/src/compose/boundary/shortcut.rs)): bật smart case thì `Cts`, `CTS` bung, `cTs` được mở lại nhưng không bung; tắt smart case thì chỉ đúng chữ đã lưu mới bung.
- Chữ không phải âm tiết được mở lại thì phím thô chính là chữ đó, nên gõ tiếp `g` cho phím `ctsg` và ranh giới tra thấy chữ tắt như thường.
- Chữ tiếng Anh cũng được mở lại khi tiếng Việt đang bật. Phím dấu chỉ đặt lên âm tiết thật, nên `hello` + `s` vẫn là `hellos`, còn từ gần âm tiết như `die` + `e` thành `diê`. `d␣` ⌫ `d` ra `đ` (trước đây `dd`, trừ khi bảng có chữ tắt bắt đầu bằng `d`), giống `a␣` ⌫ `a` ra `â`. Trên Android và macOS chữ đang mở lại hiện gạch chân như vùng đang gõ.
- Từ chối chữ mở đầu bằng chữ số (`500` với chữ tắt `500k`): gõ thẳng thì `500k` là số kèm đơn vị và không bung, mở lại không được làm khác. Từ chối cả chữ chứa ký tự ranh giới (dấu cách, dấu câu).
- `ctss␣` ⌫ mở lại ngay `ctss`, nên ⌫ tiếp theo chỉ rút ngắn từ đang gõ thành `cts` (`backspace_inside_a_reopened_word_then_retones` cũng đi đường này với `dungh`).
- Áp dụng cho mọi nền tảng đang gọi `adopt` khi Backspace: Windows, Linux non-preedit, Android, iOS, và macOS khi bật sửa dấu sau Backspace (`RetoneScan`). macOS có `testTheEngineReopensAnEnglishWord`. Công cụ chuyển mã gọi một hàm `adopt` khác, không bị ảnh hưởng.
- Chế độ tiếng Anh: engine hỗ trợ, nhưng hiện chỉ shell desktop (Windows) gọi `adopt` khi tắt tiếng Việt. Android, iOS, Linux và macOS chỉ mở lại từ khi bật tiếng Việt.
- Chi phí: khi tiếng Việt đang bật, `adopt` không duyệt bảng chữ tắt. Nó chỉ chạy khi Backspace lùi vào từ đã xong, nên đường gõ thường không tốn thêm.
- Vừa hoàn tác một lần bung rồi xóa dấu cách: chữ tắt được mở lại nhưng lệnh bỏ qua một lần vẫn còn, nên Space tiếp theo giữ nguyên chữ tắt.

### Giới hạn đã biết

- Từ có dạng trên màn hình đã là một âm tiết Việt thì gõ tiếp vẫn có thể bị đặt dấu: `tax␣` ⌫ `es` ra `tães`, `ex␣` ⌫ `ample` ra `ẽample`, `test␣` ⌫ `s` ra `tets`, `task` gõ thường ra `ták`. Phím thô mất khi từ được chốt, nên mở lại chỉ còn chữ đang hiện (`tã`, `ẽ`, `tét`) và không phục hồi về tiếng Anh được như khi gõ liền.
- Chỉ khớp chữ đang hiện. Chữ tắt lưu dạng phím thô (`ddc`, màn hình hiện `đc`) không sửa được theo cách này.
- Chữ tắt dài hơn cửa sổ nhìn lại của nền tảng không sửa được: Android và macOS chỉ đọc 12 ký tự trước con trỏ.
- Phần nhớ 256 byte của desktop rộng hơn 64 byte cũ, nên nếu app tự sửa chữ mà hook không thấy (Word AutoCorrect đổi `dont` thành `don't`), phần nhớ lệch xa hơn. Rủi ro này có từ trước và vẫn được chặn bằng mọi sự kiện gọi `CommittedTail::clear` (click, phím mũi tên, đổi focus).

### Đoạn xóa dài

`CommittedTail` trên desktop chỉ nhớ 64 byte cuối ([retone.rs:27](../../crates/funput-desktop/src/retone.rs:27)). Xóa lùi qua một đoạn dài hơn thì quên chữ tắt nằm trước đó. Tăng `CAPACITY` lên 256 byte: vẫn rẻ, đủ cho vài câu ngắn. Đây là trường hợp ngách, không cố khớp Unikey ở mọi độ dài.

### Kiểm thử

- `crates/funput-engine/tests/adopt.rs`: khi tiếng Việt bật, mọi từ được mở lại, kể cả chữ không phải chữ tắt (`ctx`, `hello`, `kx`) và khi tắt gõ tắt (`cts` mở lại, Space không bung). Chữ tắt đúng thì bung (`k`; `cts` rồi `g`). `cTs` mở lại nhưng không bung; tắt smart case thì `Cts` không bung, `cts` rồi `g` bung. Từ chối rỗng, dấu cách, dấu câu và chữ số đầu (`500`). Chế độ tiếng Anh chỉ nhận đầu chữ tắt khi bật gõ tắt tiếng Anh. Chữ tắt vừa bị hoàn tác vẫn giữ nguyên khi mở lại.
- `crates/funput-desktop/src/shell/tests.rs` (qua `ShellState` thật): sửa chữ tắt ở chế độ tiếng Anh; `d␣` ⌫ `d` ra `đ` khi bảng có `dc`.
- `tests/alloc_budget.rs`: khi tiếng Việt bật, `adopt("chào")` và `adopt("Cts")` không cấp phát lần nào, vì không kiểm âm tiết, không duyệt bảng và buffer được đổ tại chỗ. Khi tắt tiếng Việt, `adopt("Cts")` duyệt bảng và chỉ được phép đúng 1 lần cấp phát (hạ chữ thường để tra).
- `crates/funput-desktop/tests/retone.rs`: `ctss␣` ⌫⌫ `g␣` → `cơm tấm Sài Gòn␣`; `Ctss␣` → `Cơm tấm Sài Gòn␣`; `ctsgx␣` ⌫⌫ Space bung; xóa lùi qua 160 byte `abc abc …` về chữ tắt rồi sửa vẫn bung (test này hỏng với 64 byte cũ); `hello␣` ⌫ `s` vẫn ra `hellos`.
- Không chạy differential: `adopt` chỉ chạy khi Backspace lùi vào từ đã xong, đường gõ thường không đi qua.

## 4. Chữ hoa lẫn khi gõ và chữ tắt trùng

Trạng thái: đã làm. Giao diện báo trùng mới có Windows; Android, iOS vẫn chặn trùng nguyên văn như trước, chưa cảnh báo khác hoa/thường. Các nền tảng khác làm sau, khi bản Windows đã thử tay và chạy ổn. Nguồn: #582 (góp ý ngày 21/11 về `BBh`), #782 mục 2.

### Hiện trạng

`classify_case` ([shortcut/case.rs](../../crates/funput-engine/src/compose/boundary/shortcut/case.rs)) chỉ nhận ba dạng sạch: toàn thường, hoa chữ đầu (phần sau thường), toàn hoa. Dạng lẫn rơi về khớp nguyên văn. Bảng có `bbh` → `bún bò Huế`:

| Gõ | Dạng | Ra |
|---|---|---|
| `bbh` | thường | bún bò Huế |
| `Bbh` | hoa chữ đầu | Bún bò Huế |
| `BBH` | toàn hoa | BÚN BÒ HUẾ |
| `BBh` | lẫn | `BBh` (không bung) |

Gõ nhanh, giữ Shift lâu quá một nhịp ra đúng `BBh`. Chữ tắt thường là chuỗi vô nghĩa, nên `BBh` gần như chắc chắn là `Bbh` gõ lỡ, không phải một chữ người dùng muốn giữ.

Chống trùng chữ tắt chưa thống nhất giữa các nền tảng:

- **Windows:** không kiểm tra. Thêm chữ tắt đã có thì ra hai dòng ([shell/shortcuts.rs](../../crates/funput-desktop/src/shell/shortcuts.rs)). `push_shortcuts` nạp lần lượt vào engine nên dòng sau thắng; dòng trước vẫn hiện và vẫn được lưu nhưng không bao giờ bung.
- **Android, iOS:** chặn khi trùng nguyên văn (`ShortcutLibrary.isDuplicate`), báo lỗi và khóa nút Lưu. Không gộp hoa/thường, nên `vn` và `VN` không tính là trùng.
- **Nhập file** ([transfer/apply.rs](../../crates/funput-config/src/transfer/apply.rs)): gộp theo chữ tắt, chữ tắt đã có thì bị ghi đè; trong cùng một file UniKey, dòng sau thắng.

### Quyết định: chữ đang gõ

Luật mới cho **chữ đang gõ**: chữ cái đầu hoa và không phải toàn hoa thì là hoa chữ đầu.

| Gõ | Dạng | Ra |
|---|---|---|
| `Bbh`, `BBh`, `BbH` | hoa chữ đầu | Bún bò Huế |
| `BBH` | toàn hoa | BÚN BÒ HUẾ |
| `bBh`, `bBH` | lẫn, khớp nguyên văn | không bung (chữ đầu thường thì không phải lỗi Shift) |

Chữ tắt một chữ cái và hai chữ cái không đổi: `B` vẫn là hoa chữ đầu, `BB` vẫn là toàn hoa.

Rủi ro: một chữ hoa lẫn gõ có chủ ý (`PhD`, `MHz`) mà dạng chữ thường trùng một chữ tắt (`phd`) sẽ bung. Chấp nhận: chữ tắt hiếm khi trùng những chữ này, và Backspace hoàn tác hay Ctrl vẫn giữ được chữ gốc.

### Quyết định: chữ đã lưu giữ luật cũ

Chỉ nới ở phía chữ đang gõ. Phía chữ đã lưu giữ nguyên ba dạng sạch như hiện nay:

- Chữ tắt lưu dạng lẫn (`PhD`, `iOS`, `BBh`) vẫn chỉ khớp nguyên văn. Nếu áp luật mới cho chữ đã lưu thì `PhD` thành hoa chữ đầu, vào `CaseIndex`, và gõ `phd` cũng bung nó.
- Nhập file UniKey (`normalize_trigger`, [unikey/trigger.rs](../../crates/funput-config/src/unikey/trigger.rs)) không đổi: một chữ tắt `BBh` trong file vẫn được lưu là `BBh`, không bị gộp thành `bbh`.
- Bảng có đúng `BBh` thì gõ `BBh` khớp nguyên văn trước, như mọi chữ tắt khác.

### Engine

- Hai cách đọc nằm ở `funput_core::shortcut` ([shortcut/case.rs](../../crates/funput-core/src/shortcut/case.rs)): `typed_case` cho chữ đang gõ (luật mới), `stored_case` cho chữ đã lưu (luật cũ). Engine và `funput-config` cùng gọi, không còn bản chép tay.
- `table_form` (tra khi bung) và `starts_a_trigger` (mở lại sau Backspace) dùng `typed_case`.
- `CaseIndex::covers`, `rank` và mức gốc trong `raise` dùng `stored_case`.
- `normalize_trigger` ([unikey/trigger.rs](../../crates/funput-config/src/unikey/trigger.rs)) gọi thẳng `stored_case`.
- Phần đầu ký hiệu của [shortcut-glued-words.md](shortcut-glued-words.md) không ảnh hưởng: cả hai luật chỉ xét chữ cái.

### Chữ tắt trùng

Ai cũng đồng ý chặn trùng chữ tắt, không chặn trùng nội dung: người dùng cần `ct` và `cta` cùng ra `cơm tấm` trong lúc tập thói quen mới.

Thế nào là trùng phải theo đúng cách engine tra bảng:

| Bảng đã có | Thêm | Xử lý |
|---|---|---|
| `ct` | `ct` | Chặn: "Chữ tắt này đã có", trỏ tới dòng đang có để sửa |
| `ct` | `cta` | Cho thêm (khác chữ tắt) |
| `tp` | `TP` | Cho thêm, kèm cảnh báo: gõ `tp` ra nội dung của `tp`, gõ `TP` ra nội dung của `TP`, gõ `Tp` ra nội dung của `tp` |
| `iOS` | `ios` | Cho thêm, không cảnh báo (`iOS` chỉ khớp nguyên văn, hai chữ tắt không che nhau) |

- Android, iOS đã chặn trùng nguyên văn, chỉ thêm cảnh báo khác hoa/thường. Windows cần cả hai, và bảng đang có dòng trùng thì đánh dấu dòng không bao giờ bung.
- Windows (đã làm, [shell/shortcuts/check.rs](../../crates/funput-desktop/src/shell/shortcuts/check.rs)): "chặn" theo hai trường hợp.
  - **Đang gõ trong trang Gõ tắt:** chữ tắt trùng nguyên văn hoặc để trống thì không lưu. Mục mới chưa bấm Lưu được; mục có sẵn hiện "Chưa lưu" và giữ bản cũ.
  - **Bảng đã có sẵn dòng trùng** (bảng cũ, sửa file bằng tay): dòng đầu tiên thắng, dòng sau hiện lỗi "Chữ tắt này đã có trong bảng, dòng này không bung." và không vào engine. Trước đây dòng sau thắng một cách lặng lẽ. Dòng vẫn được lưu, để bảng cũ không mất gì, và nằm trong bộ lọc "Cần xem".
  - Cả bảng được kiểm tra trong một lượt, nên vài nghìn dòng vẫn chỉ tốn vài mili giây.
- Chỉ khác hoa/thường thì **không chặn**, vì engine cố ý cho hai dạng cùng tồn tại (mục "Chữ tắt lưu bằng chữ hoa" ở trên). Cảnh báo để người dùng biết dạng nào thắng.
- Phép so khớp nằm trong Rust, cạnh hàm kiểm tra hình dạng chữ tắt của [shortcut-glued-words.md](shortcut-glued-words.md) mục 3. Giao diện mọi nền tảng gọi chung, không tự viết lại luật.
- Nhập file: dòng trùng nguyên văn với bảng hoặc với dòng trước trong cùng file được xử lý theo chế độ nhập (gộp hay thay, xem [shortcut-file-sync.md](shortcut-file-sync.md)) và được đếm trong thông báo kết quả.

### Kiểm thử

- `crates/funput-engine/tests/words/shortcut.rs`: `BBh`, `BbH` bung hoa chữ đầu; `bBh` không bung; `BBH` vẫn toàn hoa; bảng có `BBh` thì gõ `BBh` khớp nguyên văn; chữ tắt lưu `PhD` không bung khi gõ `phd`; tắt smart case thì `BBh` chỉ khớp nguyên văn.
- `shortcut/table.rs`: chỉ mục không nhận chữ tắt lưu dạng lẫn.
- `crates/funput-engine/tests/adopt.rs`: `BBs` mở lại được khi bảng có `bbsg`.
- `crates/funput-config/src/unikey/tests.rs`: nhập `BBh` giữ nguyên `BBh`.
- Phép so trùng: bảng ca ở trên.
