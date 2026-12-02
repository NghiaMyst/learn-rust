# Rust

- System programming language -> biên dịch trực tiếp ra mã máy (binary native)
- Hiệu năng ngang C/C++ nhưng support Garbage Collector

- Cơ chế đặc trưng là **Ownership & Borrow Checker**
- Kiểm tra garbage/etc ngay trong Compile Time - loại bỏ được khá nhiều lỗi quan trọng như null-pointer, use-after-free

## CLI - Công cụ

`rustup` - quản lý phiên bản

`rustc` - trình biên dịch

`cargo` - all in one, quản lý dependency, package, chạy test, docs, etc

`rustfmt` - autoformat

```bash
edition = "2024" # 
newline_style = "Unix"
max_width = 100
tab_spaces = 4
```

`clippy` - Linter

## Điểm mạnh

- An toàn và đa luồng
- Hiệu năng cao
- Hệ thống kiểu dữ liệu
- Tooling/Compiler tốt
- Cross-platform

## Điểm yếu

- Thay đổi tư duy với conecpt Ownership/Borrow
- Thời gian biên dịch chậm hơn 
- Prototype ban đầu chậm hơn
- /target khá nặng

## Một số câu lệnh

```bash
cargo new folder_path;
cargo new folder_path --lib; # chỉ tạo library khong có hàm main();

cargo check -p name # kiểm tra lỗi cú pháp
cargo test -p name # chạy unit test của project
cargo run -p name # Biên dịch và chạy

cargo fmt --all # chạy format và lint
cargo clippy -p name --all-targets -- -D warnings 

```