# Rust & Cargo Cheatsheet

## Lệnh Cargo cơ bản

| Lệnh | Ý nghĩa |
| :--- | :--- |
| `cargo run -p <pkg>` | Biên dịch và chạy một crate trong workspace |
| `cargo test --workspace` | Chạy toàn bộ unit & integration tests |
| `cargo test -p <pkg> -- --nocapture` | Chạy test và in `println!` ra màn hình |
| `cargo check --workspace` | Kiểm tra lỗi biên dịch nhanh (không tạo binary) |
| `cargo clippy --workspace --all-targets` | Phân tích static lint và gợi ý viết Rust chuẩn hơn |
| `cargo fmt --all` | Tự động format toàn bộ code theo `rustfmt.toml` |
| `cargo doc --open` | Tạo và mở tài liệu API cho project |

## Quy tắc viết code cross-platform (Linux & Windows)

1. **Đường dẫn file**: Luôn dùng `std::path::Path` / `std::path::PathBuf` thay vì nối chuỗi bằng `/` hay `\`.
2. **Line endings**: Dùng `.lines()` thay vì `.split('\n')` để xử lý đúng cả `\n` (Linux) và `\r\n` (Windows).
3. **Biến môi trường**: Dùng `std::env::var(...)` và `std::env::temp_dir()`.
4. **Kiểm tra OS lúc biên dịch / chạy**: Dùng `cfg!(windows)`, `cfg!(unix)` hoặc `std::env::consts::OS`.
