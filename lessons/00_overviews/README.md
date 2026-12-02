# 00 - Tổng quan về Rust

## 1. Rust là gì?

**Rust** là ngôn ngữ lập trình hệ thống (*systems programming language*) biên dịch trực tiếp ra mã máy (*native binary*), hướng tới mục tiêu: **hiệu năng ngang C/C++ nhưng an toàn bộ nhớ ngay tại thời điểm biên dịch mà không cần Garbage Collector (GC)**.

Điểm cốt lõi của Rust là hệ thống **Ownership & Borrow Checker**:
- Kiểm tra quyền sở hữu và vòng đời bộ nhớ ngay lúc biên dịch (*compile-time*).
- Trong *safe Rust*, loại bỏ gần như triệt để các lỗi kinh điển như `null pointer`, `use-after-free`, `double free`, và `data race` khi chạy đa luồng.

Ứng dụng phổ biến: CLI/DevTools (`ripgrep`, `ruff`, `uv`, `swc`), backend hiệu năng cao, hệ thống nhúng, OS/Kernel, WebAssembly (WASM), database, game engine.

---

## 2. Công cụ & Các file Config trong Repo (Linux ↔ Windows)

### Bộ công cụ cốt lõi
- **`rustup`**: Quản lý phiên bản Rust toolchain (`stable`, `nightly`, target cross-compile).
- **`rustc`**: Trình biên dịch Rust.
- **`cargo`**: Công cụ đa năng: quản lý dependency, build, chạy (`cargo run`), test (`cargo test`), tạo doc (`cargo doc`).
- **`rustfmt`**: Tự động format code theo chuẩn thống nhất.
- **`clippy`**: Linter giúp phát hiện anti-pattern và gợi ý viết code chuẩn *idiomatic Rust*.

### Các file config chính của workspace
- `Cargo.toml`: Định nghĩa Cargo Workspace (`members`), `edition = "2024"`, `resolver = "2"`, và lints chung.
- `Cargo.lock`: Khóa phiên bản dependency chính xác để build nhất quán trên mọi máy.
- `rust-toolchain.toml`: Đồng bộ toolchain `stable` cùng `rustfmt` và `clippy` trên cả Linux & Windows.
- `rustfmt.toml`: Chuẩn hóa style code (`newline_style = "Unix"`, `max_width = 100`, `tab_spaces = 4`).
- `.gitattributes` & `.editorconfig`: Ép chuẩn line ending `LF` trên cả Linux và Windows (chỉ giữ `CRLF` cho `.bat`/`.cmd`/`.ps1`).
- `.github/workflows/ci.yml`: Tự động chạy `cargo fmt`, `cargo clippy`, `cargo test` trên cả `ubuntu-latest` và `windows-latest`.

---

## 3. Điểm mạnh & Điểm yếu

### Điểm mạnh
1. **An toàn bộ nhớ & đa luồng tại compile-time** (*Fearless Concurrency*).
2. **Hiệu năng cao & ổn định**: Không có GC pause, hỗ trợ *zero-cost abstractions*, tối ưu hóa sâu qua LLVM.
3. **Hệ thống kiểu mạnh & tường minh**: Không có `null` truyền thống (dùng `Option<T>`), không có exception ẩn (dùng `Result<T, E>`), kết hợp `enum` và `match`.
4. **Tooling xuất sắc**: `cargo`, `clippy`, `rustfmt`, và thông báo lỗi từ `rustc` rất chi tiết.
5. **Cross-platform tốt**: Viết 1 lần bằng thư viện chuẩn (`std::path::PathBuf`, `std::fs`, ...) chạy đồng nhất trên Linux, Windows, macOS.

### Điểm yếu / Thách thức
1. **Đường cong học tập dốc**: Ownership, Borrowing (`&T`, `&mut T`) và Lifetimes (`'a`) đòi hỏi thay đổi tư duy ban đầu.
2. **Thời gian biên dịch chậm hơn** Go, JS/TS, C# khi dự án lớn.
3. **Prototype ban đầu chậm hơn** vì phải thiết kế rõ quyền sở hữu dữ liệu từ sớm.
4. **Thư mục `target/` khá nặng** (dùng Cargo Workspace giúp chia sẻ dependency và giảm dung lượng).

---

## 4. Flow biên dịch & thực thi của các nhóm ngôn ngữ

### Nhóm 1: Thông dịch (Python - CPython)
```text
Code (.py) ──► Bytecode (.pyc) ──► Python VM (diễn giải từng lệnh lúc chạy) ──► CPU
```

### Nhóm 2: Bytecode trung gian + JIT + GC (C#, Java)
```text
C#:   Code (.cs)   ──► Roslyn ──► IL (.dll)       ──► .NET CLR (JIT + GC) ──► CPU
Java: Code (.java) ──► javac  ──► Bytecode (.jar) ──► JVM      (JIT + GC) ──► CPU
```

### Nhóm 3: Mã máy (Native) + có GC (Go)
```text
Code (.go) ──► Go Compiler ──► File mã máy (.exe / ELF) [kèm Go Runtime + GC] ──► CPU
```

### Nhóm 4: Mã máy (Native) + KHÔNG GC (C, C++, Rust)
```text
Rust: Code (.rs) ──► rustc (Borrow Checker + MIR) ──► LLVM (tối ưu sâu) ──► Mã máy thuần ──► CPU
```

> **Tại sao Rust nhanh?** Không chỉ vì biên dịch thẳng ra mã máy (bỏ qua VM), mà còn nhờ: **(1) Không có GC**, **(2) Bố trí bộ nhớ thân thiện CPU cache (Stack/liền kề)**, và **(3) LLVM tối ưu mạnh dựa trên đảm bảo an toàn của Borrow Checker**.

---

## 5. Quản lý bộ nhớ & Garbage Collector: C++ vs C# vs Rust

| Ngôn ngữ | Ai giải phóng RAM? | Thời điểm giải phóng | Đánh đổi |
| :--- | :--- | :--- | :--- |
| **C / C++ (cổ điển)** | Lập trình viên (`delete` / `free`) | Chính xác tại dòng `delete` | Dễ gặp *memory leak*, *use-after-free*, *double free* |
| **C# / Java (GC)** | Runtime (Garbage Collector) | **Không cố định** (*non-deterministic*): chạy khi RAM đầy / tới chu kỳ quét Gen 0/1/2 | Code nhàn, an toàn, nhưng tốn RAM hơn & có *GC pause* |
| **Rust (Ownership)** | Trình biên dịch (`rustc`) tự chèn `drop` | **Chính xác ngay khi biến ra khỏi `{ ... }` (hết scope)** | Không phải `delete` thủ công, không tốn GC lúc chạy; cần tuân thủ luật Borrow Checker |

> **Lưu ý về C#:** Khi một HTTP request kết thúc, các object không còn tham chiếu sẽ trở thành ứng viên để GC dọn ở đợt quét tiếp theo (không xóa ngay lập tức). Thứ được dọn ngay theo vòng request trong ASP.NET Core là `IDisposable` (`using`) / DI Scoped để đóng tài nguyên hệ thống (DB connection, file handle). Trong Rust, **mọi biến** đều tự động được giải phóng ngay khi hết scope giống như `using` của C#.
