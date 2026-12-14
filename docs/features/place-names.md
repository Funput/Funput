# Địa danh Tây Nguyên và tên dân tộc

## Trạng thái

Có trong core (`funput-core`) và engine (`funput-engine`), nên cả 5 nền tảng đều
nhận qua funput-ffi / funput-jni mà không cần sửa shell.

## Mục tiêu

Gõ được địa danh và tên dân tộc có cách viết khác âm tiết tiếng Việt thuần —
`Đắk Lắk`, `Krông Pắc`, `M'Đrắk`, `Chư Păh`, `Ia Kdăm`, `Xtiêng`, `Hrê` — mà
English restore vẫn trả `draw`, `cash`, `cool`, `know` về đúng tiếng Anh.

Địa danh Tây Bắc (`Mường Nhé`, `Sìn Hồ`, `Mù Cang Chải`…) viết theo chính tả tiếng
Việt thường, nên không cần ngoại lệ nào.

## Những gì được chấp nhận

| Cách viết | Ví dụ | Telex | VNI |
|---|---|---|---|
| Âm cuối `k` đọc như `c` — chỉ trong tên có thật (bảng dưới) | `Đắk`, `Lắk`, `Búk` | ✓ | ✓ |
| Cụm âm đầu tiếng Anh cũng có (`bl br dr đr gl gr kl kr phl pl pr bh`) — chỉ nhận vần của tên có thật (bảng dưới) | `Krông`, `Plông`, `Đrắk`, `Phlắc` | ✓ | ✓ |
| Cụm âm đầu tiếng Anh không có (`kp kd kb kt ktl km khl hr hđr hm hn mr mđh rc rl rs tb xr xt dl`) — vần nào cũng được | `Kpă`, `Kdăm`, `Rcăm`, `Dliê`, `Xtiêng` | ✓ | ✓ |
| Âm cuối `h`, `l`, `r` | `Păh`, `Tẻh`, `Nuôl`, `Blơr` | Flip / phím kép | ✓ khi dấu gõ trước âm cuối (`Pa8h`); dấu sau cùng (`Pah8`) → Flip |
| Âm cuối tắc không dấu thanh | `Môt`, `Mâp`, `Trôk` | Flip hai lần | ✓ |

Cụm dùng chung với tiếng Anh chỉ nhận vần của những tên cần nó. Vần nào khác cũng là
tiếng Anh (#818): `green` → `grên`, `plans` → `plán`, `proof` → `prồ`, nên ranh giới từ
trả lại phím đã gõ. Danh sách liệt kê **tên**, không liệt kê từ tiếng Anh: tên thì
hữu hạn, còn từ tiếng Anh thì không, nên cả từ không có trong từ điển nào
(`prams` → `prám`) cũng được trả lại.

| Cụm | Vần nhận | Tên |
|---|---|---|
| `bh` | `ôc` | Ea Bhốk |
| `bl` | (không vần nào) | Blơr: âm cuối `r` chỉ VNI nhận |
| `br` | `âu` | Brâu |
| `dr` | `ăng`, `ang` | Ea Drăng, Chư Drăng, Pơng Drang |
| `đr` | `ăc` | M'Đrắk |
| `gl` | `ong` | Đắk Glong |
| `gr` | `ai` | Ia Grai |
| `kl` | `y` | Ea Kly |
| `kr` | `ông`, `ơng` | Krông Pắc, Krông Búk, Đắk Krơng |
| `phl` | `ăc`, `ao` | Phlắc Khlá, Khlá Phlạo |
| `pl` | `ông` | Kon Plông |
| `pr` | `ông` | Chư Prông |

Vần ở dạng không dấu thanh (`Krống` vẫn là `krông`), `k` cuối đọc như `c`.

Âm cuối `k` cũng vậy: tiếng Anh có rất nhiều từ tận cùng bằng `k` (`task` → `ták`,
`books` → `bốk`, `ask` → `ák`). Vì thế ở ranh giới từ, `k` cuối chỉ được giữ trong các
âm tiết của tên có thật. Lúc đang gõ, `k` vẫn đọc như `c` để tên nhận dấu thanh bình
thường. Sau cụm âm đầu tiếng Anh không có (`kp`, `hr`, `xt`…) thì `k` cuối luôn được
giữ (`Kpắk`), vì cụm đó đã đủ chứng minh đây là tên.

| Âm tiết | Tên |
|---|---|
| `đắk`, `đăk` | Đắk Lắk, Đắk Nông, Đăk Glei |
| `đak` | Đak Pơ, Đak Đoa |
| `lắk` | Đắk Lắk |
| `búk` | Krông Búk |
| `bhốk` | Ea Bhốk |
| `đrắk` | M'Đrắk |

Cách gõ khi Telex va chạm với phím:

- `r` là phím hỏi, `a…a` là mũ. Gõ phím hai lần để lấy chữ thường:
  `Karr` → `Kar` (Ea Kar), `garr` → `gar` (Cư M'gar), `Anaa` → `Ana` (Krông Ana),
  `Blowrr` → `Blơr`.
- Âm cuối `h` bị English restore ngay khi gõ (`Pawh`): bấm **Flip** để lấy lại
  `Păh`.
- Âm cuối tắc không dấu (`Môt`) bị restore ở Space: bấm Flip hai lần trước Space để
  ghim dạng tiếng Việt.
- `Tbuăn`: gõ `w` sau âm cuối (`Tbuanw`). Vì `ua` + `w` luôn là `ưa`, như `mưa`.

## Vì sao không rộng hơn

Mỗi ngoại lệ chỉ rộng đến mức tiếng Anh cho phép. Những thứ cố ý để ngoài:

- **Âm cuối `h`/`l`/`r` trong Telex.** `s` + `h` chính là đuôi `sh` (`cash` →
  `cáh`, `bush` → `búh`); mũ trễ biến `aha` thành `âh`; `cool` → `côl`; `r` là phím
  hỏi. Buffer không phân biệt được những từ đó với `Păh`, nên chỉ VNI nhận các âm
  cuối này.
- **Âm cuối `h`/`l`/`r` trong VNI khi dấu gõ sau cùng.** Ở VNI, tiếng Anh chỉ tới
  được các âm cuối này qua số dính chữ (`bar1`, `ver2`, `cool2`), và về phím thì
  `Pah8` giống hệt `bar8`. Vì vậy một phím số rơi vào từ chưa có dấu nào được xét
  chặt; bấm Flip để lấy lại `Păh`. Gõ dấu trước âm cuối (`Pa8h`), hoặc thêm số vào
  từ đã có dấu (`Pa8h1` → `Pắh`), thì không có gì để nhầm.
- **Vần khác sau cụm dùng chung.** Để mọi vần tiếng Việt đi sau `gr`, `pl`… thì
  `green`, `plans`, `grow`, `priest` không còn trả về tiếng Anh. Muốn thêm một vần thì
  phải có một tên thật cần nó.
- **`k` cuối ngoài tên.** Để `k` cuối đi sau mọi âm đầu thì `task`, `ask`, `books`,
  `desk` không còn trả về tiếng Anh. Cái giá còn lại là chấp nhận được: từ tiếng Anh
  trùng phím với đúng một tên vẫn ra tên (`busk` → `búk`, `lawks` → `lắk`).
- **Cụm `kn`, `sl`, `sr`.** `know` → `knơ`, `knee` → `knê`, `slow` → `slơ`. Vì vậy
  `Ea Knuếc`, `Slìn`, `SRó` chưa gõ được dấu.
- **Âm đầu `j`, `f`, `w`, `z`.** Đây là phím Telex; trong VNI, `win10` sẽ thành
  `win`. Vì vậy chúng không được nhận mặc định; bật tuỳ chọn
  [phụ âm đầu mở rộng](extra-onsets.md) để gõ `Cư Jút`.
- **Âm cuối tắc không dấu với âm đầu thường.** `moot` → `môt`, `book` → `bôk`.

## Kiến trúc

- `validation/ethnic/` giữ **mọi** ngoại lệ, mỗi cụm kèm tên thật cần đến nó:
  - `clusters.rs`: `ClusterKind::Shared` / `Distinct`, xét theo **phím** gõ ra cụm
    chứ không theo chữ. Telex đánh `đ` từ một `d` gõ sau, nên `đr` dùng chung `dr`
    với tiếng Anh. `SHARED` ghi mỗi cụm kèm các vần nó nhận, và
    `shared_cluster_takes` là nơi duy nhất đọc các vần đó (gọi từ `classify` trong
    `validation/syllable/status.rs`).
  - `final_k.rs`: `NAMES`, các âm tiết của tên viết `k` cuối, và `final_k_takes`,
    cũng được gọi từ `classify`.
  - `mod.rs`: `admits` (vần sau cụm distinct) và `closes_with_name_final` (âm cuối
    `h`/`l`/`r` sau nguyên âm mà tiếng Việt khép được: `ăh` như `ăn`).
- `is_complete_syllable` (ranh giới từ) và `is_definitely_invalid` (eager restore)
  hỏi `ethnic`. `is_definitely_invalid_in(buffer, method)` cho VNI nhận thêm âm cuối
  của tên riêng; `is_dead_end` trong `compose/pipeline.rs` của engine quyết định
  từng phím dùng cách đọc nào, dựa vào thứ tự phím (số rơi vào từ trần → chặt).
- `apply_stroke` không đánh `đ` trễ vào một `d` mở đầu cụm phụ âm (`droid`,
  `dried`): `đ` tiếng Việt luôn đứng trước nguyên âm, còn `Đr` được gõ ngay tại chỗ.

## Thêm một tên mới

1. Tìm đúng loại: cụm âm đầu hay âm cuối.
2. Cụm mới: thêm vào `SHARED` nếu có từ tiếng Anh bắt đầu bằng các phím đó
   (`grep -ci '^<cụm>' /usr/share/dict/words`), kèm đúng các vần mà tên cần; ngược
   lại vào `DISTINCT`. Một tên mới sau cụm dùng chung đã có thì chỉ thêm vần của nó.
   Luôn ghi tên thật bên cạnh.
3. Thêm tên vào `tests/restore/place_names.rs` (engine) hoặc
   `tests/spellcheck_corpus.rs` (core), và một từ tiếng Anh mà ngoại lệ đó có thể
   làm hỏng vào test tiếng Anh của đúng loại đó trong `place_names.rs`
   (`english_still_restores_in_telex`, hoặc test của cụm dùng chung, của `k` cuối).
   Gõ tên kèm dấu thanh nếu không có phím nào biến đổi chữ, vì từ gõ ra y như phím
   thì không bao giờ bị trả về và test không thể đỏ.
4. Chạy differential: từ điển tiếng Anh gõ Telex qua engine, so với `main`. Không
   được có từ nào trước đây restore mà nay không restore.
