# Learn Rust

Workspace học Rust theo lộ trình từ cơ bản đến nâng cao, tương thích hoàn toàn giữa **Linux** và **Windows** (chuẩn hóa LF line endings, `rust-toolchain.toml`, `rustfmt.toml`, và GitHub Actions CI chạy trên cả `ubuntu-latest` & `windows-latest`).

## Cài đặt môi trường

### Linux (Ubuntu / Debian / Arch / Fedora...)

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

### Windows (PowerShell)

1. Cài **Visual Studio C++ Build Tools** (chọn workload *Desktop development with C++*).
2. Cài Rust qua `rustup-init.exe` tại <https://rustup.rs> hoặc bằng `winget`:

```powershell
winget install Rustlang.Rustup
```

3. Mở lại PowerShell và kiểm tra:

```powershell
rustc --version
cargo --version
```

> File `rust-toolchain.toml` sẽ tự động đồng bộ `stable` + `rustfmt` + `clippy` trên cả hai hệ điều hành.

## Cấu trúc Workspace

```text
learn-rust/
├── Cargo.toml                  # Cargo workspace root
├── rust-toolchain.toml         # Đồng bộ toolchain (stable, rustfmt, clippy)
├── rustfmt.toml                # Quy tắc format code (Unix LF)
├── .gitattributes              # Chuẩn hóa line endings Linux <-> Windows
├── .editorconfig               # Quy tắc editor đồng nhất
├── .github/workflows/ci.yml    # CI chạy tự động trên Ubuntu & Windows
├── lessons/
│   ├── 01_basics/              # Biến, kiểu dữ liệu, hàm, control flow
│   ├── 02_ownership/           # Ownership, move, borrowing, slices
│   ├── 03_structs_enums/       # Struct, impl, Enum, Option, pattern matching
│   ├── 04_collections_errors/  # Vec, String, HashMap, Result, ? operator
│   ├── 05_generics_traits/     # Generics, Traits, Trait bounds, Lifetimes
│   ├── 06_iterators_closures/  # Closures, Iterators, combinators
│   └── 07_concurrency/         # Threads, Channels (mpsc), Arc<Mutex<T>>
├── projects/                   # Thư mục cho các mini-project thực hành
└── notes/
    └── cheatsheet.md           # Ghi chú nhanh các lệnh Cargo & cú pháp Rust
```

## Các lệnh thường dùng (Linux & Windows giống nhau)

```bash
# Chạy một bài học cụ thể
cargo run -p lesson_01_basics
cargo run -p lesson_02_ownership

# Chạy toàn bộ test của workspace
cargo test --workspace

# Chạy test của một bài cụ thể
cargo test -p lesson_03_structs_enums

# Kiểm tra format & lint (giống CI)
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
```

## Lộ trình học

- [ ] **01 - Basics**: Biến, `mut`, shadowing, kiểu dữ liệu, hàm, `if`/`loop`/`while`/`for`
- [ ] **02 - Ownership**: Move, Clone, Copy, Borrowing (`&T`, `&mut T`), Slices
- [ ] **03 - Structs & Enums**: `struct`, `impl`, `enum`, `Option<T>`, `match`, `if let`
- [ ] **04 - Collections & Errors**: `Vec`, `String`, `HashMap`, `Result<T, E>`, `?`, custom errors
- [ ] **05 - Generics & Traits**: Generics, `trait`, trait bounds, lifetimes (`'a`)
- [ ] **06 - Iterators & Closures**: Closures (`Fn`, `FnMut`, `FnOnce`), iterator chains
- [ ] **07 - Concurrency**: `std::thread`, `mpsc::channel`, `Arc<Mutex<T>>`
- [ ] **Mini Projects**: Tự xây dựng CLI tool hoặc ứng dụng nhỏ trong `projects/`
