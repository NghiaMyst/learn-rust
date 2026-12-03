//! Project 03: Task Board CLI (tương thích Linux & Windows).
//!
//! Chạy thử bằng: `cargo run -p task_board`

use std::io::{self, Write};
use task_board::{Priority, TaskBoard};

fn main() {
    println!("=== Task Board CLI (Lesson 03: Structs & Enums) ===");

    let mut board = TaskBoard::new();
    // Tạo sẵn vài task mẫu để dễ thử nghiệm
    board.add_task(String::from("Đọc lý thuyết Bài 03"), Priority::High);
    board.add_task(String::from("Hoàn thành Project 03"), Priority::Medium);

    loop {
        print_menu(&board);

        let choice = read_input("Chọn chức năng (1-6 hoặc q để thoát): ");

        match choice.as_str() {
            "1" => {
                // Thêm task mới
                let title = read_input("Tên task: ");
                if title.is_empty() {
                    println!("Tên task không được rỗng!");
                    continue;
                }
                let prio_str = read_input("Độ ưu tiên (low / medium / high): ");
                match Priority::from_input(&prio_str) {
                    Some(priority) => {
                        let id = board.add_task(title, priority);
                        println!("=> Đã thêm task #{id}!");
                    }
                    None => println!("Độ ưu tiên không hợp lệ!"),
                }
            }
            "2" => {
                // TODO: Cập nhật tiến độ (%) cho task theo ID
                // Gợi ý: dùng `read_u32("Nhập ID task: ")`, `read_u8("Nhập % (0-100): ")`
                // rồi gọi `board.find_mut(id)` -> `task.update_progress(percent)`
                let _ = read_u8 as fn(&str) -> Option<u8>;
                todo!("Chức năng 2: Cập nhật tiến độ task")
            }
            "3" => {
                // TODO: Đánh dấu task bị Blocked kèm lý do
                // Gợi ý: đọc id, đọc lý do, tìm bằng `board.find_mut(id)` -> `task.block(reason)`
                todo!("Chức năng 3: Đánh dấu Blocked")
            }
            "4" => {
                // TODO: Đánh dấu hoàn thành (Done) theo ID
                todo!("Chức năng 4: Đánh dấu Done")
            }
            "5" => {
                // TODO: Xóa task theo ID bằng `board.remove(id)` và in tên task vừa xóa
                todo!("Chức năng 5: Xóa task")
            }
            "6" => {
                // Xem chi tiết 1 task bằng `board.find(id)`
                if let Some(id) = read_u32("Nhập ID task: ") {
                    match board.find(id) {
                        Some(task) => {
                            println!("Chi tiết: {}", task.summary());
                            println!("Có thể làm tiếp: {}", task.is_actionable());
                        }
                        None => println!("Không tìm thấy task #{id}!"),
                    }
                }
            }
            "q" | "Q" => {
                println!("Tạm biệt!");
                break;
            }
            _ => println!("Lựa chọn không hợp lệ!"),
        }
    }
}

fn print_menu(board: &TaskBoard) {
    println!();
    println!(
        "--- Danh sách Task ({} tổng, {} hoàn thành) ---",
        board.all_tasks().len(),
        board.count_done()
    );
    if board.all_tasks().is_empty() {
        println!("(Chưa có task nào)");
    } else {
        for task in board.all_tasks() {
            println!("  {}", task.summary());
        }
    }
    println!("----------------------------------------------");
    println!("1. Thêm task mới");
    println!("2. Cập nhật tiến độ (%)");
    println!("3. Đánh dấu bị chặn (Blocked)");
    println!("4. Đánh dấu hoàn thành (Done)");
    println!("5. Xóa task");
    println!("6. Xem chi tiết task");
    println!("q. Thoát");
}

fn read_input(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout().flush().expect("failed to flush stdout");

    let mut buffer = String::new();
    io::stdin()
        .read_line(&mut buffer)
        .expect("failed to read line");

    buffer.trim().to_string()
}

fn read_u32(prompt: &str) -> Option<u32> {
    let raw = read_input(prompt);
    match raw.parse::<u32>() {
        Ok(num) => Some(num),
        Err(_) => {
            println!("'{raw}' không phải số nguyên hợp lệ!");
            None
        }
    }
}

fn read_u8(prompt: &str) -> Option<u8> {
    let raw = read_input(prompt);
    match raw.parse::<u8>() {
        Ok(num) => Some(num),
        Err(_) => {
            println!("'{raw}' không phải số từ 0-255 hợp lệ!");
            None
        }
    }
}
