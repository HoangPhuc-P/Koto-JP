# Chính sách bảo mật (Security Policy)

## Các phiên bản được hỗ trợ

| Phiên bản | Trạng thái hỗ trợ |
| :--- | :--- |
| `4.4.x` (Windows, macOS, Android, iOS — Lõi Rust + GPUI 0.3 + Jetpack Compose + SwiftUI) | Có |

---

## Kiến trúc bảo mật & Quyền riêng tư

- **Học tập 100% offline, không thu thập dữ liệu:** Mọi thao tác tra cứu từ điển, lập lịch ôn FSRS v5 (từ vựng, ngữ pháp, Kanji), tạo câu hỏi trắc nghiệm, thi thử JLPT (`exam_history`), sao lưu `.kotojp` và thống kê học tập đều chạy hoàn toàn trên thiết bị, không có telemetry hay SDK phân tích/quảng cáo.
- **Tự động cập nhật có chữ ký số (Windows & Android, người dùng tự bật/bấm):**
  - Ứng dụng chỉ gửi yêu cầu mạng khi kiểm tra cập nhật từ GitHub chính thức.
  - Mọi yêu cầu và chuyển hướng đều bị giới hạn ở HTTPS (cổng 443, không chứa userInfo, không cho phép `..`) tới các tên miền phát hành GitHub chính thức: `api.github.com/repos/<repo>/`, `github.com/<repo>/releases/download/`, `raw.githubusercontent.com/<repo>/updater-metadata/`, `objects.githubusercontent.com` và `release-assets.githubusercontent.com`.
  - Siêu dữ liệu bản phát hành (`manifest.json`) luôn được xác minh bằng chữ ký số **Ed25519** (`manifest.json.sig`) với khóa công khai nhúng sẵn khi biên dịch trước khi tin cậy URL tải, kích thước hay mã băm.
  - Tệp tải về phải khớp chính xác dung lượng byte và mã băm **SHA-256**, vượt qua kiểm tra **chống hạ cấp phiên bản** (`versionCode` lớn hơn trên Android; SemVer lớn hơn trên Windows) và kiểm tra toàn vẹn nền tảng (header PE + `--self-test` + sao lưu `.bak` tự hoàn tác trên Windows; kiểm tra package ID và ghim chứng chỉ ký trên Android).
- **Đồng bộ nhanh Wi-Fi qua mã QR (2 chiều, không qua đám mây):**
  - Máy chủ nội bộ trên Desktop (`apppc-rs/src/lan_sync.rs`) chỉ bật khi người dùng mở hộp thoại đồng bộ QR, dùng cổng ngẫu nhiên có thời gian tự tắt **3 phút**, giới hạn dung lượng yêu cầu và xác thực **mã PIN 6 chữ số** theo thời gian hằng (`X-KotoJP-Pin`).
  - Kết nối mạng LAN sử dụng **TLS tự ký** (`rcgen` + `tokio-rustls`) **ghim dấu vân tay chứng chỉ SHA-256** ngay trong mã QR, kết hợp nén gzip và **mã hóa AES-256-GCM** với `AAD = b"kotojp-sync-v1"` trong `kotojp-core/src/sync.rs` (giới hạn giải nén tối đa 32 MB).
  - Ứng dụng Android (`LanSyncClient.kt`) và iOS (`LanSyncClient.swift`) chỉ cho phép kết nối tới **địa chỉ IPv4 nội bộ RFC1918** (`10.x.x.x`, `172.16–31.x.x`, `192.168.x.x`).
  - Quét mã QR trên Android dùng **CameraX + ZXing** hoàn toàn offline (không dùng Google Play Services); quyền `CAMERA` chỉ được hỏi khi mở màn hình quét QR.
- **Đồng bộ 2 chiều thư mục đám mây có mã hóa tùy chọn (`.kotojp.enc`):**
  - Hỗ trợ đặt mật khẩu mã hóa chuẩn **`KOTOENC2:`** dùng **PBKDF2-HMAC-SHA256 (600.000 vòng)** + **AES-256-GCM** kèm xóa khóa tạm trong bộ nhớ (`kotojp-core/src/db/backup/codec.rs`), vẫn đọc tương thích bản sao lưu `KOTOENC1:` cũ.
- **Tích hợp giọng đọc cục bộ an toàn:**
  - Windows mặc định dùng giọng đọc offline **OneCore / SAPI** (gửi payload `rate|base64(utf8)` qua stdin, không nội suy chuỗi dòng lệnh). macOS dùng lệnh `say` nội bộ.
  - Tùy chọn **VOICEVOX Engine nội bộ** chỉ kết nối tới địa chỉ loopback **`http://127.0.0.1:50021`**, không gửi văn bản ra internet.
  - Android tắt sao lưu tự động tệp SQLite WAL đang chạy của hệ điều hành (`allowBackup="false"`), thay bằng tệp sao lưu `.kotojp` chủ động và đồng bộ QR/Cloud mã hóa.
- **Bảo vệ khóa ký & chuỗi cung ứng CI:**
  - Toàn bộ khóa ký (`.jks`, `.keystore`, `.pfx`, `.p12`, `scripts/.update-signing.key`, `keystore.properties`) đều nằm trong `.gitignore` và được CI `repo-hygiene` kiểm tra tự động.
  - Tất cả 54 tham chiếu GitHub Actions `uses:` trong `.github/workflows/{ci,release,security}.yml` đều ghim theo commit SHA 40 ký tự cố định.
  - `Cargo.lock` được quét định kỳ và đạt **0 lỗ hổng bảo mật RustSec** ở bản v4.4.0.

---

## Báo cáo lỗ hổng bảo mật

1. **Không** công khai lỗ hổng bảo mật nếu lỗi có thể ảnh hưởng tới người dùng đang sử dụng.
2. Sử dụng tính năng **Private Vulnerability Reporting** trên GitHub tại [HoangPhuc-P/Koto-JP/security/advisories/new](https://github.com/HoangPhuc-P/Koto-JP/security/advisories/new) (tab **Security → Report a vulnerability**).
3. Vui lòng cung cấp các bước tái hiện, thành phần bị ảnh hưởng (`kotojp-core`, `kotojp-ui`, `apppc-rs`, `appandroid-kt` hoặc `appios-swift`) và đánh giá mức độ ảnh hưởng.

Dự án cố gắng phản hồi báo cáo trong vòng 72 giờ.
