# Hướng Dẫn Sử Dụng KotoJP (v4.4.0)

KotoJP là ứng dụng học tiếng Nhật & từ điển Việt–Nhật **100% offline & mã nguồn mở miễn phí** (không quảng cáo, không theo dõi, không cần tài khoản), đồng bộ 2 chiều giữa **Windows, macOS, Android và iOS** qua **mã QR Wi-Fi nội bộ** hoặc **thư mục Cloud (tùy chọn mã hóa `.kotojp.enc`)**.

Bộ dữ liệu tích hợp sẵn (**đồng đều 100% cho cả 5 cấp JLPT N5 → N1**, giấy phép `CC-BY-SA 4.0`):
- **7.115 từ vựng JLPT N5–N1** chia thành **238 bài học song ngữ `JP (VI)`** (N5: 666 · N4: 601 · N3: 807 · N2: 1.737 · N1: 3.304; **100%** `exampleRomaji`, ghi chú thuần Việt thống nhất, **0** placeholder).
- **23.000 từ điển Việt–Nhật** (100% nghĩa tiếng Việt, **100%** ví dụ song ngữ JP+VI sạch **0** placeholder, 18.068 biểu đồ cao độ Pitch Accent, 452 từ mượn Gairaigo).
- **2.136 Kanji Jōyō** (**2.136/2.136** gắn nhãn JLPT N5–N1 đầy đủ, 100% âm **Hán Việt chuẩn hóa**, nghĩa tiếng Việt, hoạt ảnh thứ tự nét, **tập viết chấm điểm trực tiếp KanjiVG** & ôn **`kanji_srs`** FSRS v5).
- **450 mẫu ngữ pháp N5–N1** (N5: 80 · N4: 85 · N3: 105 · N2: 100 · N1: 80) kèm **SRS FSRS v5** và **450/450 (100%)** câu điền chỗ trống.
- **50 bài Đọc hiểu Dokkai** (10 bài/cấp N5–N1, **112 câu hỏi trắc nghiệm** có Furigana, bản dịch và từ vựng trọng tâm).
- **Bảng chữ cái Hiragana & Katakana** (142 ký tự có mẹo nhớ tiếng Việt & phát âm).

---

## Tải về & Cài đặt

| Thiết bị | Cách tải & cài đặt |
| :--- | :--- |
| **Windows PC (Portable)** | Tải [`KotoJP-windows-x64.zip`](https://github.com/HoangPhuc-P/Koto-JP/releases/latest/download/KotoJP-windows-x64.zip), giải nén thư mục `KotoJP` rồi mở **`KotoJP.exe`** (dữ liệu nằm gọn trong `kotojp_data/`). Hỗ trợ **Scoop** (`packaging/scoop/kotojp.json`). |
| **Windows PC (Cài đặt)** | Tải [`KotoJP-windows-x64-setup.exe`](https://github.com/HoangPhuc-P/Koto-JP/releases/latest/download/KotoJP-windows-x64-setup.exe) để cài vào Start Menu (giữ nguyên dữ liệu học khi nâng cấp). Hỗ trợ **Winget** (`packaging/winget/`). |
| **macOS (13.0+)** | Kiểm tra [trang GitHub Releases](https://github.com/HoangPhuc-P/Koto-JP/releases) (`KotoJP-macos.dmg` khi có bản build), cài qua **Homebrew Cask** (`packaging/homebrew/kotojp.rb`), hoặc tự build từ mã nguồn. |
| **Android (8.0+)** | Tải [`KotoJP-android.apk`](https://github.com/HoangPhuc-P/Koto-JP/releases/latest/download/KotoJP-android.apk) (1 bản APK GitHub duy nhất có tự cập nhật an toàn) về điện thoại và chạm để cài đặt. |
| **iOS (16.0+)** | Cài `KotoJP-ios-unsigned.ipa` (khi đính kèm trên [Releases](https://github.com/HoangPhuc-P/Koto-JP/releases)) qua **AltStore / SideStore / TrollStore**, hoặc tự build từ `appios-swift/` bằng Xcode. |

---

## 1. Bắt đầu nhanh (Lần đầu mở app)

Ở màn hình **Hôm nay**, bạn chọn 2 thông tin nhỏ:
1. **Trình độ mục tiêu:** `Chưa biết chữ`, `N5`, `N4`, `N3`, `N2`, `N1`, hoặc `Tất cả`.
   - Nếu chọn **Chưa biết chữ**, app hiện ngay lối tắt 1 chạm dẫn thẳng vào **Bảng chữ cái (Hiragana/Katakana)**.
   - Từ `N5` đến `N1`, thẻ tiến độ và lộ trình hằng ngày tự động tính theo đúng cấp độ bạn chọn!
2. **Nhịp học mỗi ngày:** `10`, `20`, hoặc `30` thẻ/ngày (có thể đổi bất cứ lúc nào trong **Thống kê**).

> Bạn chưa học gì trong ngày? Màn hình sẽ hiển thị **"Sẵn sàng bắt đầu buổi học hôm nay!"** cùng nút **"Bắt đầu học"** — chỉ khi đạt đủ mục tiêu mới báo hoàn thành!

---

## 2. Năm Màn Hình Học Tập

### 1. Hôm nay
- **Nút chuyển cấp nhanh `N5 | N4 | N3 | N2 | N1` & thẻ tiến độ đúng cấp:** Hiển thị % thành thạo riêng cho từng trụ cột (Từ vựng · Kanji · Ngữ pháp · Đọc hiểu · Điểm thi thử cao nhất) của cấp mục tiêu.
- **Placement Test 2 phút:** Làm 10 câu nhanh để app tự gợi ý trình độ phù hợp (`Mới học`, `N5`–`N1`).
- **Lộ trình 3 bước hôm nay:** Đồng đều cho N5–N1 (Ôn từ vựng, Ôn Ngữ pháp & Kanji, 1 bài Đọc hiểu đúng cấp; chỉ gợi ý bước Kana khi chọn `Chưa biết chữ`).
- **Khiên bảo vệ chuỗi học (Streak Freeze):** Tự động tặng 1 khiên mỗi 7 ngày liên tiếp (tối đa 3 khiên).

### 2. Tra cứu (23.000 từ · 2.136 Kanji Jōyō)
- Tìm tức thì theo Kanji, Hiragana/Katakana, Romaji, **Hán Việt**, tiếng Việt không dấu, tiếng Anh hoặc từ mượn **Gairaigo**.
- **Lọc theo cấp độ JLPT** (`Tất cả`, `N5`–`N1`) và theo nguồn (`Giáo trình`, `Từ điển mở rộng`, `Từ của tôi`).
- **Tự tách thể động từ/tính từ:** gõ `tabenakatta` hoặc `食べなかった` → tự gợi ý dạng gốc `食べる`.
- Xem biểu đồ **Pitch Accent**, phân tách từng chữ Hán kèm **Xem nét / Tập viết KanjiVG chấm điểm trực tiếp**, bảng chia **10 thể** có phát âm từng dòng, **lịch sử tra cứu** và **`+ Thêm vào SRS`**.

### 3. Luyện tập (4 Chế độ)
Có bộ lọc **JLPT** (`Tất cả / N5–N1`) và **danh sách bài học nhóm theo cấp độ** (238 bài song ngữ `JP (VI)`).
1. **Thẻ ghi nhớ:** Lật thẻ xem đáp án rồi chấm 4 mức (`Quên rồi`, `Hơi khó`, `Nhớ tốt`, `Quá dễ`). Có **Hoàn tác**, trộn thẻ, **ghi chú cá nhân** và tự phát âm khi lật.
   - *Phím tắt máy tính:* `Space` (lật thẻ), `1`–`4` (chấm điểm), `Z` / `Backspace` (hoàn tác), `A` (nghe lại), `R` (trộn), `S` (yêu thích).
2. **Trắc nghiệm (4 chế độ):** `Nghĩa Việt`, `Cách đọc`, `Điền chỗ trống`, và `Nghe hiểu` (có tốc độ **`0.75x / 1.0x`**, nghe lại và **`Ẩn/Hiện chữ`**).
3. **Gõ đáp án:** Tự động chuyển **Romaji → Hiragana** ngay khi gõ.
4. **Thi thử JLPT (4 phần):** Chọn cấp độ `N5`–`N1` (pool câu hỏi riêng theo đúng cấp) và chế độ **`Nhanh (20 câu · 15p)`** hoặc **`Đầy đủ (40 câu · 35p)`** có đồng hồ đếm ngược, phần **`Nghe hiểu · TTS (聴解)`**, tự lưu kết quả vào **Lịch sử Thi thử** và nút **`+ Thêm câu sai vào SRS`**.

### 4. Khóa học (5 Mục)
1. **Từ vựng:** **238 bài học song ngữ `JP (VI)`** từ N5 đến N1 + bộ **Từ của tôi**.
2. **Kanji N5–N1:** Lọc đủ **2.136 chữ** theo cấp độ (`N5: 79, N4: 166, N3: 367, N2: 367, N1: 1.157`), thanh tiến độ riêng, tập viết **KanjiVG chấm điểm trực tiếp** và nút **`Ôn Kanji (SRS)`** (FSRS v5 4 mức chấm, lưu điểm nét cao nhất).
3. **Ngữ pháp:** **450 mẫu ngữ pháp N5–N1** với tìm kiếm trực tiếp, **`Ôn Ngữ pháp (SRS)`** (FSRS v5 4 mức chấm), đánh dấu `Đã thuộc` và **Quiz Ngữ pháp** (**450/450** hỗ trợ điền chỗ trống).
4. **Đọc hiểu (Dokkai):** **50 bài đọc** (10 bài/cấp N5–N1) kèm bật/tắt Furigana, bật/tắt Dịch nghĩa, từ vựng trọng tâm và **112 câu trắc nghiệm** có giải thích.
5. **Bảng chữ cái:** Biểu đồ **Hiragana & Katakana** tương tác có mẹo nhớ tiếng Việt, phát âm và **mini-quiz**.

### 5. Thống kê, VOICEVOX nội bộ, Đồng bộ Cloud 2 chiều & Giấy phép
- **Bản đồ làm chủ JLPT N5 → N1** (5 hàng × 5 trụ cột) & **Lịch sử Thi thử** gần đây.
- **Biểu đồ chuyên cần 30 ngày**, **Dự báo ôn tập 14 ngày**, thanh **Mức độ thành thạo** và danh sách **Từ hay quên**.
- **Cài đặt học tập & SRS nâng cao (thu gọn):** Đổi trình độ mục tiêu, mục tiêu ngày, giao diện, Romaji, tự đọc khi lật thẻ, độ ghi nhớ (`85% / 90% / 94%`) và số thẻ mới/ngày.
- **Giọng đọc offline & VOICEVOX nội bộ (Desktop):** Mặc định dùng giọng hệ thống **Windows OneCore / SAPI offline** (hoặc `say` trên macOS). Tùy chọn bật **VOICEVOX Engine nội bộ (`http://127.0.0.1:50021`)** — miễn phí, mã nguồn mở, giọng Nhật neural tự nhiên **100% cục bộ** (không gửi dữ liệu ra mạng ngoài). Android & iOS dùng giọng đọc hệ thống.
- **Đồng bộ 2 chiều thư mục Cloud (OneDrive / Google Drive / iCloud Drive):** Đọc tệp hiện có → gộp 2 chiều (**từ vựng, ghi chú, Kanji SRS, ngữ pháp SRS, đọc hiểu, lịch sử thi thử**) → ghi nguyên tử. Hỗ trợ **mật khẩu mã hóa tùy chọn** (`.kotojp.enc` chuẩn **`KOTOENC2:`** PBKDF2-HMAC-SHA256 600.000 vòng + AES-256-GCM).
- **Xuất thẻ sang Anki (`.tsv`)** & **Đồng bộ nhanh Wi-Fi (QR Code — 2 chiều, TLS + AES-256-GCM)**.
- **Giới thiệu, Giấy phép & Quyền riêng tư:** Xem rõ giấy phép **MIT** (mã nguồn) / **CC-BY-SA 4.0** (dữ liệu), toàn văn giấy phép trong `LICENSES/` và chính sách quyền riêng tư tiếng Việt (0 telemetry, 0 quảng cáo).

---

## 3. Tra cứu nhanh mọi lúc mọi nơi

- **Windows:** `Ctrl + K` (trong app) hoặc `Ctrl + Shift + J` (toàn hệ thống, tự đọc từ ngắn trong clipboard).
- **macOS:** `Cmd + K` (tra nhanh trong ứng dụng).
- **Android:** Bôi đen văn bản ở bất kỳ ứng dụng nào → chọn **`Tra KotoJP`** (hoặc dùng nút Chia sẻ).
- **iOS:** Mở nút kính lúp nhanh trong app và tiện ích **WidgetKit** trên màn hình chính.
