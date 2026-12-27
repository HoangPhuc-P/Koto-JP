# Hướng Dẫn Sử Dụng KotoJP (v4.1.0)

KotoJP là ứng dụng học tiếng Nhật & từ điển Việt–Nhật **100% offline** (không quảng cáo, không theo dõi, không cần tài khoản), đồng bộ nhanh giữa **Windows, macOS, Android và iOS** chỉ bằng **1 lần quét mã QR qua Wi-Fi nội bộ**.

Bộ dữ liệu tích hợp sẵn:
- **7.115 từ vựng JLPT N5–N1** chia thành **237 bài học theo chủ đề** (N5: 666 · N4: 601 · N3: 807 · N2: 1.737 · N1: 3.304).
- **23.000 từ điển Việt–Nhật** (100% nghĩa tiếng Việt, 8.788 ví dụ song ngữ JP+VI, 17.865 biểu đồ cao độ Pitch Accent, 503 từ mượn Gairaigo).
- **2.136 Kanji Jōyō** (100% âm **Hán Việt chuẩn hóa**, nghĩa tiếng Việt & hoạt ảnh thứ tự nét **KanjiVG**).
- **150 mẫu ngữ pháp N5–N1** (N5: 40 · N4: 35 · N3: 30 · N2: 25 · N1: 20).
- **Bảng chữ cái Hiragana & Katakana** (142 ký tự có mẹo nhớ tiếng Việt & phát âm).

---

## Tải về & Cài đặt

| Thiết bị | Cách tải & cài đặt |
| :--- | :--- |
| **Windows PC (Portable)** | Tải [`KotoJP-windows-x64.zip`](https://github.com/HoangPhuc-P/Koto-JP/releases/latest/download/KotoJP-windows-x64.zip), giải nén thư mục `KotoJP` rồi mở **`KotoJP.exe`** (dữ liệu nằm gọn trong `kotojp_data/`). |
| **Windows PC (Cài đặt)** | Tải [`KotoJP-windows-x64-setup.exe`](https://github.com/HoangPhuc-P/Koto-JP/releases/latest/download/KotoJP-windows-x64-setup.exe) để cài vào Start Menu (giữ nguyên dữ liệu học khi nâng cấp/gỡ cài đặt trừ khi bạn chọn xóa). |
| **macOS (13.0+)** | Tải [`KotoJP-macos.dmg`](https://github.com/HoangPhuc-P/Koto-JP/releases/latest/download/KotoJP-macos.dmg), mở ra và kéo **KotoJP** vào thư mục `Applications`. |
| **Android (8.0+)** | Tải [`KotoJP-android.apk`](https://github.com/HoangPhuc-P/Koto-JP/releases/latest/download/KotoJP-android.apk) về điện thoại và chạm để cài đặt. |
| **iOS (16.0+)** | Cài qua **TestFlight** (khi bản phát hành App Store sẵn sàng) hoặc build từ mã nguồn `appios-swift/`. |

---

## 1. Bắt đầu nhanh (Lần đầu mở app)

Ở màn hình **Hôm nay**, bạn chọn 2 thông tin nhỏ:
1. **Trình độ mục tiêu:** `Chưa biết chữ`, `N5`, `N4`, `N3`, `N2`, `N1`, hoặc `Tất cả`.
   - Nếu chọn **Chưa biết chữ**, app hiện ngay lối tắt 1 chạm dẫn thẳng vào **Bảng chữ cái (Hiragana/Katakana)**.
2. **Nhịp học mỗi ngày:** `10`, `20`, hoặc `30` thẻ/ngày (có thể đổi bất cứ lúc nào trong **Thống kê**).

> Bạn chưa học gì trong ngày? Màn hình sẽ hiển thị **"Sẵn sàng bắt đầu buổi học hôm nay!"** cùng nút **"Bắt đầu học"** — chỉ khi đạt đủ mục tiêu mới báo hoàn thành!

---

## 2. Năm Màn Hình Học Tập

### 1. Hôm nay
- Thẻ mục tiêu hàng ngày + nút **Ôn ngay** / **Bắt đầu học** tập trung đúng cấp độ JLPT bạn đã chọn.
- Xem **Chuỗi học**, **Đã thuộc**, **Độ ghi nhớ**, nhắc ôn từ hay quên và **3 bài học đề xuất**.

### 2. Tra cứu (23.000 từ · 2.136 Kanji Jōyō)
- Tìm tức thì theo Kanji, Hiragana/Katakana, Romaji, **Hán Việt**, tiếng Việt không dấu, tiếng Anh hoặc từ mượn **Gairaigo**.
- **Lọc theo cấp độ JLPT** (`Tất cả`, `N5`, `N4`, `N3`, `N2`, `N1`) và theo nguồn (`Giáo trình`, `Từ điển mở rộng`, `Từ của tôi`).
- **Tự tách thể động từ/tính từ:** gõ `tabenakatta` hoặc `食べなかった` → tự gợi ý dạng gốc `食べる`.
- Xem biểu đồ **Pitch Accent**, phân tách từng chữ Hán kèm nét viết **KanjiVG**, bảng chia **10 thể** có phát âm từng dòng, lưu **lịch sử tra cứu** và bấm **`+ Thêm vào SRS`** để đưa từ mới vào bộ **Từ của tôi**.

### 3. Luyện tập (3 Chế độ)
Có bộ lọc **JLPT** (`Tất cả / N5–N1`) và **danh sách bài học nhóm theo cấp độ** gọn gàng (thay vì danh sách dài 237 bài).
1. **Thẻ ghi nhớ:** Lật thẻ xem đáp án rồi chấm 4 mức (`Quên rồi`, `Hơi khó`, `Nhớ tốt`, `Quá dễ`). Có **Hoàn tác**, trộn thẻ, **ghi chú cá nhân** và tự phát âm khi lật.
   - *Phím tắt máy tính:* `Space` (lật thẻ), `1`–`4` (chấm điểm), `Z` / `Backspace` (hoàn tác), `A` (nghe lại), `R` (trộn), `S` (yêu thích).
2. **Trắc nghiệm (4 chế độ):** `Chọn nghĩa`, `Chọn cách đọc`, `Nghe hiểu`, và `Điền vào câu` — mọi câu trả lời đều cộng thẳng vào mục tiêu ngày & chuỗi học.
3. **Gõ đáp án:** Tự động chuyển **Romaji → Hiragana** ngay khi gõ (không cần cài bộ gõ tiếng Nhật).

### 4. Khóa học (3 Mục)
1. **Từ vựng:** **237 bài học theo chủ đề** từ N5 đến N1 (`Bài 1 → Bài 237`) + bộ **Từ của tôi**.
2. **Ngữ pháp:** **150 mẫu ngữ pháp N5–N1** với **tìm kiếm trực tiếp**, nút đánh dấu **`Đã thuộc`**, thanh tiến độ và **`Luyện trắc nghiệm Ngữ pháp`**.
3. **Bảng chữ cái:** Biểu đồ **Hiragana & Katakana** tương tác — chạm vào từng chữ để nghe phát âm, xem mẹo nhớ tiếng Việt và làm **mini-quiz** nhận diện mặt chữ!

### 5. Thống kê, Âm thanh, Sao lưu Cloud & Đồng bộ QR
- **Biểu đồ chuyên cần 30 ngày**, **Dự báo ôn tập 14 ngày**, thanh **Mức độ thành thạo** và danh sách **Từ hay quên**.
- **Cài đặt học tập:** Đổi trình độ mục tiêu, mục tiêu ngày, độ ghi nhớ (`85% / 90% / 95%`), số thẻ mới/ngày, bật/tắt **Romaji**, **Tự đọc khi lật thẻ**.
- **Giờ nhắc ôn tùy chỉnh (Android & iOS):** Tự chọn đúng giờ nhắc học mỗi ngày (mặc định `20:00`).
- **Giọng đọc & phương án dự phòng (Windows):** Nếu máy Windows chưa cài gói giọng tiếng Nhật, app hiện nút **`Mở cài đặt giọng đọc`** (`ms-settings:speech`). Bạn cũng có thể tự bật tùy chọn **Phát âm dự phòng qua mạng** (mặc định **TẮT** — khi bật sẽ lưu đệm audio dùng lại offline). Trên macOS, Android và iOS dùng sẵn giọng đọc hệ thống mượt mà.
- **Tự động sao lưu vào thư mục Cloud:** Chọn thư mục **OneDrive / Google Drive / iCloud Drive** (hoặc thư mục máy) để app tự lưu tệp `kotojp-auto-backup.kotojp` sau mỗi lần ôn tập hoặc đồng bộ.
- **Xuất thẻ sang Anki (`.tsv`):** 1 chạm xuất toàn bộ từ vựng (hoặc theo cấp độ/bài học) ra định dạng chuẩn Anki TSV để học kèm nếu muốn.
- **Đồng bộ nhanh Wi-Fi (QR Code — 2 chiều, 100% offline):**
  1. Đảm bảo máy tính (Windows/macOS) và điện thoại (Android/iOS) dùng chung mạng Wi-Fi.
  2. Trên máy tính: **Thống kê → Đồng bộ nhanh (QR Code)** → **Tạo mã QR** (hiệu lực 3 phút, có mã xác thực và PIN 6 số).
  3. Trên điện thoại: **Thống kê → Quét QR đồng bộ PC** → quét mã (hoặc nhập tay). Toàn bộ tiến độ thẻ ôn, từ yêu thích, **Từ của tôi**, ghi chú cá nhân và tiến độ ngữ pháp được gộp **2 chiều** an toàn trong `<1 giây`.
- **Cập nhật ứng dụng:** Tự kiểm tra nhẹ tối đa **1 lần/24h** hoặc bấm **Kiểm tra cập nhật** thủ công; luôn giữ nguyên toàn bộ dữ liệu học tập.

---

## 3. Tra cứu nhanh mọi lúc mọi nơi

- **Windows:** `Ctrl + K` (trong app) hoặc `Ctrl + Shift + J` (toàn hệ thống, tự đọc từ ngắn trong clipboard).
- **macOS:** `Cmd + K` (tra nhanh trong ứng dụng).
- **Android:** Bôi đen văn bản ở bất kỳ ứng dụng nào → chọn **`Tra KotoJP`** (hoặc dùng nút Chia sẻ).
- **iOS:** Mở nút kính lúp nhanh trong app và tiện ích **WidgetKit** trên màn hình chính.
