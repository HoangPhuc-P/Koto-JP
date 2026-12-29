# Hướng Dẫn Sử Dụng KotoJP (v4.2.0)

KotoJP là ứng dụng học tiếng Nhật & từ điển Việt–Nhật **100% offline** (không quảng cáo, không theo dõi, không cần tài khoản), đồng bộ 2 chiều giữa **Windows, macOS, Android và iOS** qua **mã QR Wi-Fi nội bộ** hoặc **thư mục Cloud (tùy chọn mã hóa `.kotojp.enc`)**.

Bộ dữ liệu tích hợp sẵn:
- **7.115 từ vựng JLPT N5–N1** chia thành **238 bài học theo chủ đề** (N5: 666 · N4: 601 · N3: 807 · N2: 1.737 · N1: 3.304; **96,56%** hỗ trợ câu hỏi điền chỗ trống `fill_blank`).
- **23.000 từ điển Việt–Nhật** (100% nghĩa tiếng Việt đã làm sạch không còn trùng hoa/thường, **23.000 / 100%** ví dụ song ngữ JP+VI từ nguồn giấy phép mở, 18.068 biểu đồ cao độ Pitch Accent, 452 từ mượn Gairaigo).
- **2.136 Kanji Jōyō** (100% âm **Hán Việt chuẩn hóa**, nghĩa tiếng Việt, hoạt ảnh thứ tự nét & **tập viết chấm điểm trực tiếp KanjiVG**).
- **450 mẫu ngữ pháp N5–N1** (N5: 80 · N4: 85 · N3: 105 · N2: 100 · N1: 80) kèm **SRS FSRS v5** và câu điền chỗ trống.
- **50 bài Đọc hiểu Dokkai** (10 bài/cấp N5–N1, **112 câu hỏi trắc nghiệm** có Furigana, bản dịch và từ vựng trọng tâm).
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
- **Placement Test 2 phút:** Làm 10 câu nhanh để app tự gợi ý trình độ phù hợp (`Mới học`, `N5`–`N1`).
- **Lộ trình 3 bước hôm nay:** Danh sách 3 việc ngắn gọn mỗi ngày (Ôn từ vựng, Ôn ngữ pháp SRS, Đọc hiểu 1 bài Dokkai).
- **Khiên bảo vệ chuỗi học (Streak Freeze):** Tự động tặng 1 khiên mỗi 7 ngày liên tiếp (tối đa 3 khiên) để bảo vệ chuỗi nếu bạn lỡ bận 1 ngày.
- Thẻ mục tiêu hàng ngày, 3 KPI (**Chuỗi ngày**, **Đã thuộc**, **Độ nhớ**), nhắc ôn từ hay quên và **3 bài học đề xuất**.

### 2. Tra cứu (23.000 từ · 2.136 Kanji Jōyō)
- Tìm tức thì theo Kanji, Hiragana/Katakana, Romaji, **Hán Việt**, tiếng Việt không dấu, tiếng Anh hoặc từ mượn **Gairaigo**.
- **Lọc theo cấp độ JLPT** (`Tất cả`, `N5`, `N4`, `N3`, `N2`, `N1`) và theo nguồn (`Giáo trình`, `Từ điển mở rộng`, `Từ của tôi`).
- **Tự tách thể động từ/tính từ:** gõ `tabenakatta` hoặc `食べなかった` → tự gợi ý dạng gốc `食べる`.
- Xem biểu đồ **Pitch Accent**, phân tách từng chữ Hán kèm **Xem nét / Tập viết KanjiVG chấm điểm trực tiếp** (cảnh báo khi viết ngược nét), bảng chia **10 thể** có phát âm từng dòng, lưu **lịch sử tra cứu** và bấm **`+ Thêm vào SRS`**.

### 3. Luyện tập (4 Chế độ)
Có bộ lọc **JLPT** (`Tất cả / N5–N1`) và **danh sách bài học nhóm theo cấp độ** gọn gàng (238 bài).
1. **Thẻ ghi nhớ:** Lật thẻ xem đáp án rồi chấm 4 mức (`Quên rồi`, `Hơi khó`, `Nhớ tốt`, `Quá dễ`). Có **Hoàn tác**, trộn thẻ, **ghi chú cá nhân** và tự phát âm khi lật.
   - *Phím tắt máy tính:* `Space` (lật thẻ), `1`–`4` (chấm điểm), `Z` / `Backspace` (hoàn tác), `A` (nghe lại), `R` (trộn), `S` (yêu thích).
2. **Trắc nghiệm (4 chế độ):** `Nghĩa Việt`, `Cách đọc`, `Điền chỗ trống` (96,56% độ phủ), và `Nghe hiểu` (có tốc độ **`0.75x / 1.0x`**, nghe lại và **`Ẩn/Hiện chữ`**).
3. **Gõ đáp án:** Tự động chuyển **Romaji → Hiragana** ngay khi gõ.
4. **Thi thử JLPT (4 phần):** Chọn cấp độ `N5`–`N1` và chế độ **`Nhanh (20 câu · 15p)`** hoặc **`Đầy đủ (40 câu · 35p)`** có đồng hồ đếm ngược, phần nghe `Choukai`, chấm điểm đạt (tổng ≥60% & mỗi phần ≥32%) và nút **`+ Thêm câu sai vào SRS`**.

### 4. Khóa học (4 Mục)
1. **Từ vựng:** **238 bài học theo chủ đề** từ N5 đến N1 + bộ **Từ của tôi**.
2. **Ngữ pháp:** **450 mẫu ngữ pháp N5–N1** với **tìm kiếm trực tiếp**, nút **`Ôn Ngữ pháp (SRS)`** (FSRS v5 4 mức chấm + huy hiệu số mẫu đến hạn), đánh dấu `Đã thuộc` và **Quiz Ngữ pháp** (`Nghĩa` | `Điền chỗ trống`).
3. **Đọc hiểu (Dokkai):** **50 bài đọc** (10 bài/cấp N5–N1) kèm **bật/tắt Furigana**, **bật/tắt Dịch nghĩa**, **từ vựng trọng tâm** (chạm để tra nhanh) và **112 câu trắc nghiệm** có giải thích.
4. **Bảng chữ cái:** Biểu đồ **Hiragana & Katakana** tương tác — chạm vào từng chữ để nghe phát âm, xem mẹo nhớ tiếng Việt và làm **mini-quiz** nhận diện mặt chữ!

### 5. Thống kê, Âm thanh, Đồng bộ Cloud 2 chiều & Pháp lý
- **Biểu đồ chuyên cần 30 ngày**, **Dự báo ôn tập 14 ngày**, thanh **Mức độ thành thạo** và danh sách **Từ hay quên**.
- **Cài đặt học tập & SRS nâng cao (thu gọn):** Đổi trình độ mục tiêu, mục tiêu ngày, giao diện, Romaji, tự đọc khi lật thẻ; mục **Cài đặt SRS nâng cao** thu gọn chứa độ ghi nhớ (`85% / 90% / 94%`) và số thẻ mới/ngày.
- **Giọng đọc & bộ đệm offline (Windows):** Phát trực tiếp bằng `rodio` mượt mà, ưu tiên giọng **OneCore** tiếng Nhật tự nhiên, nút **`Mở cài đặt giọng đọc`**, tùy chọn **Phát âm dự phòng qua mạng** (mặc định **TẮT** — bộ đệm offline tới **100 MB** có thống kê & nút xóa đệm). macOS, Android và iOS dùng sẵn giọng đọc hệ thống mượt mà.
- **Đồng bộ 2 chiều thư mục Cloud (OneDrive / Google Drive / iCloud Drive):** Đọc tệp hiện có → gộp 2 chiều (từ vựng, ghi chú, ngữ pháp SRS, đọc hiểu) → ghi nguyên tử. Hỗ trợ **mật khẩu mã hóa tùy chọn** (lưu dưới dạng `.kotojp.enc` chuẩn **`KOTOENC2:`** PBKDF2-HMAC-SHA256 600.000 vòng + AES-256-GCM, tương thích đọc bản cũ `KOTOENC1:`).
- **Xuất thẻ sang Anki (`.tsv`)** & **Đồng bộ nhanh Wi-Fi (QR Code — 2 chiều, TLS + AES-256-GCM)**.
- **Giới thiệu, Giấy phép & Quyền riêng tư:** Xem đầy đủ bản quyền bên thứ 3 (CC-BY-SA, MIT, SIL OFL, ISC) và chính sách quyền riêng tư tiếng Việt (0 telemetry, 0 quảng cáo) ngay trong ứng dụng.

---

## 3. Tra cứu nhanh mọi lúc mọi nơi

- **Windows:** `Ctrl + K` (trong app) hoặc `Ctrl + Shift + J` (toàn hệ thống, tự đọc từ ngắn trong clipboard).
- **macOS:** `Cmd + K` (tra nhanh trong ứng dụng).
- **Android:** Bôi đen văn bản ở bất kỳ ứng dụng nào → chọn **`Tra KotoJP`** (hoặc dùng nút Chia sẻ).
- **iOS:** Mở nút kính lúp nhanh trong app và tiện ích **WidgetKit** trên màn hình chính.
