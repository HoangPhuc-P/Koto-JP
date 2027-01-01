# Hướng dẫn đóng góp cho KotoJP

Cảm ơn bạn đã quan tâm và đóng góp cho **KotoJP** — ứng dụng học tiếng Nhật JLPT N5–N1 mã nguồn mở miễn phí dành cho người Việt!

---

## Môi trường phát triển

1. **Rust (bắt buộc cho lõi & Desktop):** Cài qua [rustup.rs](https://rustup.rs/) (bao gồm `cargo`, `rustfmt`, `clippy`).
2. **Android (khi sửa `appandroid-kt/`):**
   - Cài **JDK 21**, Android SDK (`compileSdk 35`, Build Tools `36.0.0`) và Android NDK.
   - Tạo `appandroid-kt/local.properties` với `sdk.dir=...` (không bao giờ commit tệp này).
   - Dùng `cargo-ndk` + `uniffi-bindgen` khi thay đổi giao diện FFI giữa `kotojp-core` và Kotlin.
3. **macOS / iOS (khi sửa `appios-swift/` hoặc đóng gói `.dmg`):**
   - Xcode Command Line Tools (`sips`, `iconutil`, `hdiutil`) và `xcodegen` (tạo dự án `KotoJP.xcodeproj`).
   - Chạy `./scripts/build-xcframework.sh` trong `appios-swift/` khi cập nhật binding Swift.
4. **Python 3.10+ (khi sửa icon, gói dữ liệu hoặc script phát hành):**
   - Cài `pip install -r scripts/requirements-dev.txt` để kiểm tra YAML và ký manifest.

---

## Tiêu chuẩn mã nguồn & Kiểm tra trước khi gửi PR

Trước khi mở Pull Request, vui lòng chạy các lệnh kiểm tra tương ứng với phần bạn đã chỉnh sửa:

### Rust Workspace (`kotojp-core/`, `kotojp-ui/`, `apppc-rs/`)
```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

### Android (`appandroid-kt/`)
```powershell
.\gradlew.bat testDebugUnitTest lintDebug assembleDebug --console=plain -q --warning-mode=summary
```

### Biểu tượng thiết kế & Gói dữ liệu (`shared-design/`, `data/`)
- Luôn chỉnh sửa `shared-design/tokens.json`, `shared-design/app-icon.svg`, hoặc `shared-design/icons/` trước thay vì gắn cứng màu sắc/icon trong mã nền tảng.
- Chạy `python shared-design/generate_icons.py` (chạy được bằng thư viện chuẩn Python ngay cả khi không có Pillow) để đồng bộ đủ **32** icon giao diện, `shared-design/icons/app-icon.png`, `apppc-rs/icons/icon.ico` và Android mipmaps/drawables.
- Kiểm chứng gói dữ liệu sau mọi thay đổi nội dung bài học:
  ```bash
  python scripts/build-vocab-curriculum.py --verify
  python scripts/build-grammar-pack.py --verify
  python scripts/build-reading-pack.py --verify
  python scripts/build-dictionary-pack.py --verify
  ```

---

## Quy tắc bảo mật & bản quyền cho Pull Request

- **Không bao giờ commit** `.jks`, `.keystore`, `.pfx`, `.p12`, `.update-signing.key`, `keystore.properties`, `local.properties`, hoặc tệp cơ sở dữ liệu cá nhân (`kotojp.db`, `user_progress.json`).
- **Không bao giờ commit** bản scan giáo trình có bản quyền, PDF thô, hoặc dữ liệu bên thứ ba không tương thích giấy phép (xem [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)).
- Giữ ứng dụng **100% offline & miễn phí**: không thêm SDK theo dõi, quảng cáo, hoặc dịch vụ API bên ngoài bắt buộc.
- Đảm bảo **tương đồng trải nghiệm giữa N5–N1** khi thêm tính năng hoặc dữ liệu học tập mới.

---

## Quy trình gửi Pull Request

1. Fork repo và tạo nhánh mới từ `main` (ví dụ: `feat/kanji-filter` hoặc `fix/fsrs-interval`).
2. Giữ các commit gọn gàng, mô tả rõ mục đích.
3. Điền đầy đủ mẫu `.github/PULL_REQUEST_TEMPLATE.md` kèm kết quả kiểm tra thực tế.
