# Thông báo & Ghi công Bên thứ ba (Third-Party Notices)

KotoJP tích hợp hoặc kế thừa từ các dự án mã nguồn mở, bộ dữ liệu và phông chữ dưới đây.
Toàn bộ mã nguồn gốc trong kho lưu trữ này được phát hành theo giấy phép **MIT License** (xem `LICENSE`), trong khi **toàn bộ các gói dữ liệu offline đã biên dịch (`data/*.json.gz`) và lớp phủ giáo trình do KotoJP biên soạn được phân phối theo giấy phép CC-BY-SA 4.0** (đảm bảo tương thích ShareAlike với các bộ dữ liệu gốc JMdict, KANJIDIC2, Kanjium, `orme-jp` và KanjiVG). Toàn văn các giấy phép được đóng gói trong thư mục `LICENSES/` (`CC-BY-SA-4.0.txt`, `OFL-1.1.txt`, `Apache-2.0.txt`, `MPL-2.0.txt`, `BSD-3-Clause.txt`).

---

## 1. Nội dung gốc do KotoJP biên soạn (CC-BY-SA 4.0)

- **Gói ngữ pháp JLPT N5–N1 (`data/grammar_n5_n1.json.gz`)** — Nguồn JSON tại `data/sources/grammar_n5_n1.json`, biên dịch bằng `scripts/build-grammar-pack.py`. Gồm 450 mẫu ngữ pháp JLPT giải thích tiếng Việt (N5: 80, N4: 85, N3: 105, N2: 100, N1: 80) kèm ví dụ song ngữ Nhật–Việt và 450/450 (100,0%) câu điền chỗ trống `blankPromptJp`.
- **Gói đọc hiểu Dokkai JLPT N5–N1 (`data/reading_n5_n1.json.gz`)** — Nguồn JSON tại `data/sources/reading_n5_n1.json`, biên dịch bằng `scripts/build-reading-pack.py`. Gồm 100 bài đọc hiểu gốc (20 bài/cấp N5–N1) có Furigana nội dòng, bản dịch tiếng Việt, danh sách từ vựng trọng tâm và 256 câu hỏi trắc nghiệm kèm giải thích tiếng Việt.
- **Lớp phủ từ điển tiếng Việt sạch bản quyền (`data/cleanroom_vi_overrides.json.gz`, 1.070,9 KB, provenance `"kotojp-cleanroom"`)** — Gồm 14.176 mục từ điển tiếng Việt do KotoJP tự biên soạn (14.091 `meaningVi` và 14.176 cặp ví dụ Nhật–Việt; hợp nhất mặc định vào gói 23.000 mục `data/dict_core.json.gz`, không đóng gói vào APK Android) nhằm đạt 100% nghĩa Việt và 100% ví dụ song ngữ không chứa nguồn giấy phép mập mờ.
- **Phần lõi giáo trình N3 tuyển chọn (807 mục trong `data/vocab_data.json.gz`)** — 20 bài học N3 giữ nguyên ID ổn định và đã viết lại sạch phần ghi chú tiếng Việt.

### Tóm tắt dung lượng & nguồn gốc gói dữ liệu chuẩn (`data/*.provenance.json`)
- `data/vocab_data.json.gz` (**770.9 KB**, 7,115 entries / 238 bài song ngữ / 100% `exampleRomaji` / 0 placeholders): `curated_n3`: 807, `meiiie/Tatoeba`: 6,308; `hanvietMap` (10,008): `kanjidic_vn`: 7,471, `neko_kanji`: 2,373, `hanviet_overrides`: 164.
- `data/dict_core.json.gz` (**2,715.8 KB**, 23,000 entries / 0 placeholders): `meaningVi` (`kotojp-cleanroom`: 14,091, `vocab_data`: 7,230, `meiiie/Tatoeba`: 1,679); `exampleJpVi` (`kotojp-cleanroom`: 14,176, `vocab_data`: 7,118, `meiiie/Tatoeba`: 1,705, `grammar_n5_n1`: 1); 18,068 Kanjium pitch accents; 452 Gairaigo origins.
- `data/kanji_joyo.json.gz` (**927.3 KB**, 2,136 Jōyō Kanji): `hanviet` (`neko_kanji`: 1,903, `hanviet_overrides`: 164, `kanjidic_vn`: 69); `meaningVi` (`orme-jp`: 2,136); `strokePaths` (`kanjivg`: 2,136); nhãn JLPT **2,136/2,136** (`N5`: 79, `N4`: 166, `N3`: 367, `N2`: 367, `N1`: 1,157).
- `data/grammar_n5_n1.json.gz` (**70.3 KB**, 450 mẫu ngữ pháp, **450/450** `blankPromptJp`) & `data/reading_n5_n1.json.gz` (**85.6 KB**, 100 bài đọc / 256 câu trắc nghiệm).
- Tổng dung lượng 3 gói `vocab_data` + `dict_core` + `kanji_joyo`: **4.31 MB**.

---

## 2. Thuật toán & Lập lịch ôn tập (MIT License)

### FSRS v5 (Free Spaced Repetition Scheduler)
- **Nguồn:** https://github.com/open-spaced-repetition/fsrs4anki
- **Giấy phép:** MIT License
- **Sử dụng:** Bộ 19 trọng số mặc định và công thức tính độ bền trí nhớ FSRS v5 triển khai trong `kotojp-core/src/fsrs.rs`.

---

## 3. Phông chữ nhúng & Biểu tượng giao diện

### SIL Open Font License 1.1 (OFL-1.1)
- **Be Vietnam Pro** — https://github.com/bettergui/BeVietnamPro — Nhúng trong `kotojp-ui/assets/fonts/` cho chữ tiếng Việt sắc nét và căn chỉnh dấu chuẩn.
- **Noto Sans JP** — https://github.com/notofonts/noto-cjk — Nhúng trong `kotojp-ui/assets/fonts/` để hiển thị đầy đủ Hiragana, Katakana và Kanji.

### ISC License
- **Lucide-compatible UI Icon Geometry** — https://lucide.dev — Bộ icon 24×24 nét bo `2px` tối giản trong `shared-design/icons/`, nạp trực tiếp dạng GPU SVG qua `KotoAssets` (`AssetSource`) trong `kotojp-ui/src/assets.rs` và Android VectorDrawables trong `appandroid-kt/`.

---

## 4. Bộ dữ liệu Từ điển, Kanji & Ngữ liệu (Phân tách theo giấy phép)

### MIT License
- **`elzup/jlpt-word-list`** — https://github.com/elzup/jlpt-word-list — Nhãn cấp độ JLPT N5–N1.
- **`meiiie/hoc-tieng-nhat`** (bao gồm **`neko_kanji`**) — https://github.com/meiiie/hoc-tieng-nhat — Nghĩa tiếng Việt N5–N1 và âm Hán Việt cho Kanji (`neko_kanji`, dùng trong `data/vocab_data.json.gz`, `data/dict_core.json.gz` và `data/kanji_joyo.json.gz`; câu ví dụ gốc lấy từ Tatoeba theo CC BY 2.0 FR).
- **`trungnt2910/KanjiDictVN`** (**`kanjidic_vn`**) — https://github.com/trungnt2910/KanjiDictVN — Giải nghĩa Hán Nôm, bộ thủ và âm Hán Việt (dùng trong `data/vocab_data.json.gz`, `data/dict_core.json.gz` và `data/kanji_joyo.json.gz`).

### Creative Commons Attribution-ShareAlike 4.0 (CC-BY-SA 4.0)
- **EDRDG JMdict & KANJIDIC2** (qua `jmdict-simplified` & `kanji-data`)
  - https://www.edrdg.org/wiki/index.php/JMdict-EDICT_Dictionary_Project
  - https://github.com/scriptin/jmdict-simplified
  - https://github.com/davidluzgouveia/kanji-data
  - Sử dụng: Từ vựng phổ thông N5–N1, nghĩa tiếng Anh, thẻ từ loại (POS), nguồn gốc Gairaigo và siêu dữ liệu 2.136 chữ Kanji Jōyō trong `data/dict_core.json.gz` và `data/kanji_joyo.json.gz`.
- **Kanjium Pitch Accent Data** — https://github.com/mifunetoshiro/kanjium — Vị trí hạ giọng (pitch accent) biên dịch vào `data/dict_core.json.gz`.
- **`orme-jp/jlpt-kanji`** — https://github.com/orme-jp/jlpt-kanji — Nghĩa Kanji tiếng Việt trong `data/kanji_joyo.json.gz`.

### Creative Commons Attribution-ShareAlike 3.0 Unported (CC-BY-SA 3.0)
- **KanjiVG (Stroke Order SVG Data)** — https://github.com/KanjiVG/kanjivg — Tác giả: Ulrich Apel và cộng đồng đóng góp KanjiVG. Đường dẫn SVG thứ tự nét vẽ cho toàn bộ 2.136 chữ Kanji Jōyō trong `data/kanji_joyo.json.gz`, hiển thị tương tác offline trên Desktop (GPUI `PathBuilder`), Android (Compose `Canvas`) và iOS (SwiftUI).

### Creative Commons Attribution 2.0 France (CC BY 2.0 FR)
- **Tatoeba Project** — https://tatoeba.org — Cặp câu ví dụ Nhật–Việt phân phối qua `meiiie/hoc-tieng-nhat`, được đối chiếu vào `data/vocab_data.json.gz` và `data/dict_core.json.gz`.

#### Các chỉnh sửa đã thực hiện (CC-BY-SA 4.0 §3(a)(1)(C))
Để tạo các gói dữ liệu offline trong `data/*.json.gz`, KotoJP đã thực hiện các chỉnh sửa sau trên dữ liệu nguồn mở và CC-BY-SA 4.0 / 3.0:
- Lọc JMdict xuống 23.000 mục từ phổ thông N5–N1, hợp nhất nghĩa tiếng Việt, cặp câu ví dụ Nhật–Việt và chuẩn hóa âm Hán Việt.
- Chuẩn hóa chuỗi tiếng Nhật & tiếng Việt về Unicode NFC, khử trùng lặp nghĩa không phân biệt hoa/thường và đồng bộ siêu dữ liệu Romaji/POS/Gairaigo.
- Ghép dữ liệu cao độ Kanjium vào từng mục từ điển và trích xuất danh sách đường dẫn SVG KanjiVG chuẩn hóa 109×109 cho 2.136 chữ Kanji Jōyō.
- Biên dịch và nén gzip kèm tệp kiểm chứng SHA-256 `*.provenance.json` để nạp offline ổn định và tái lập được.

#### Chế độ build nguồn mở nghiêm ngặt & các nguồn đã gỡ bỏ
Chế độ nguồn mở nghiêm ngặt là **mặc định** trong `scripts/build-dictionary-pack.py` và `scripts/build-vocab-curriculum.py` (chỉ sử dụng nguồn MIT, CC-BY-SA 4.0, CC-BY-SA 3.0 và CC BY 2.0 FR cùng lớp phủ MIT `data/cleanroom_vi_overrides.json.gz`). Các nguồn trước đây có giấy phép chưa rõ ràng — **`vanvuvuong/hanviet.json`**, **`jdict`**, và **`javidic`** — đã bị **loại bỏ 100%** khỏi mọi gói dữ liệu chuẩn. Cờ `--strict-open-license` vẫn được giữ để tương thích ngược; quá trình build và `--verify` đều kiểm tra SHA-256, `entryCount` (`*.provenance.json`) và 100% độ phủ nguồn gốc.

---

## 5. Khung ứng dụng & Thư viện lõi

- **Rust (`kotojp-core`, `kotojp-ui`, `apppc-rs`)**:
  - `gpui` / `gpui_platform` (Apache-2.0, Zed Industries), `gpui-component` (Apache-2.0, Longbridge), `hound` (Apache-2.0, giải mã WAV qua `rodio`)
  - `uniffi` (MPL-2.0), `dwrote` (MPL-2.0)
  - `rusqlite` `0.44.0` + SQLite3 FTS5 nhúng sẵn (`libsqlite3-sys` `0.41.0`, MIT / Public Domain)
  - `ed25519-dalek` (BSD-3-Clause), `ring` (Apache-2.0 AND ISC), `rustls` (Apache-2.0 OR ISC OR MIT)
  - `zip` `9.10.1` (MIT), `winres` (MIT)
  - `serde` / `serde_json`, `rand`, `flate2`, `aes-gcm`, `base64`, `qrcode`, `tokio`, `tokio-rustls`, `rcgen`, `async-channel`, `rfd`, `reqwest` (chỉ kết nối loopback VOICEVOX nội bộ `http://127.0.0.1:50021`), `sha2`, `rodio` (feature `wav`; đã bỏ `symphonia` MP3), `futures-util`, `libc`, `windows`, `windows-core` (MIT OR Apache-2.0)
- **Android (`appandroid-kt`)**: Kotlin, Jetpack Compose, AndroidX Material 3, Lifecycle Compose, WorkManager, Glance AppWidget, AndroidX CameraX (`camera-core`, `camera-camera2`, `camera-lifecycle`, `camera-view`) (Apache-2.0), ZXing Core (`com.google.zxing:core`, Apache-2.0), EdDSA (`net.i2p.crypto:eddsa`, CC0), Java Native Access / JNA (LGPL-2.1 OR Apache-2.0).

Toàn văn các giấy phép được đóng gói trong thư mục `LICENSES/` (`CC-BY-SA-4.0.txt`, `OFL-1.1.txt`, `Apache-2.0.txt`, `MPL-2.0.txt`, `BSD-3-Clause.txt`).
