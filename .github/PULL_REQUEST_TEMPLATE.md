## Tóm tắt thay đổi
Mô tả ngắn gọn những gì bạn đã thay đổi và lý do.

## Các mô-đun bị ảnh hưởng
- [ ] `kotojp-core`
- [ ] `kotojp-ui`
- [ ] `apppc-rs`
- [ ] `appandroid-kt`
- [ ] `appios-swift`
- [ ] `data` / `shared-design` / `scripts` / `docs`

## Danh sách kiểm tra
- [ ] `cargo fmt --all --check` đạt
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` đạt
- [ ] `cargo test --workspace` đạt
- [ ] Android `.\gradlew.bat testDebugUnitTest lintDebug` đạt (nếu có sửa Android)
- [ ] Không commit keystore, thông tin mật, cơ sở dữ liệu cá nhân hay nội dung có bản quyền không tương thích
