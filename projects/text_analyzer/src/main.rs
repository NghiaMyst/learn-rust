//! Project 02: Text Analyzer CLI.
//!
//! Chạy thử bằng: `cargo run -p text_analyzer`

use std::io::{self, Write};
use text_analyzer::{
    append_tag, byte_len, censor_word, char_count, double_in_place, extract_in_brackets,
    first_word, into_uppercase_owned, last_word, line_count, longest_word, max_in_slice,
    normalize_whitespace, sum_slice, word_count,
};

fn main() {
    println!("=== Text Analyzer CLI (Lesson 02: Ownership & Borrowing) ===");

    let mut text = String::from("  Xin   chào [Rust]! Học Rust rất vui  ");

    loop {
        println!("\nVăn bản hiện tại: \"{text}\"");
        print_menu();

        let choice = read_input("Chọn chức năng (1-7 hoặc q để thoát): ");

        match choice.as_str() {
            "1" => {
                text = read_input("Nhập văn bản mới: ");
            }
            "2" => {
                // Mượn chỉ đọc (&str) để phân tích — `text` vẫn giữ nguyên quyền sở hữu
                println!("--- Thống kê (&str) ---");
                println!("Số byte (UTF-8): {}", byte_len(&text));
                println!("Số ký tự       : {}", char_count(&text));
                println!("Số từ          : {}", word_count(&text));
                println!("Số dòng        : {}", line_count(&text));
                println!("Từ đầu tiên    : '{}'", first_word(&text));
                println!("Từ cuối cùng   : '{}'", last_word(&text));
                println!("Từ dài nhất    : '{}'", longest_word(&text));
                match extract_in_brackets(&text) {
                    Some(inner) => println!("Trong [...]    : '{inner}'"),
                    None => println!("Trong [...]    : (không có)"),
                }
            }
            "3" => {
                let _ = normalize_whitespace;
                println!("--- Chuẩn hóa khoảng trắng (&mut String) ---");
                normalize_whitespace(&mut text);
                println!("Văn bản sau khi chuẩn hóa: {}", text);
            }
            "4" => {
                println!("--- Nối thêm tag (&mut String) ---");
                let tag = read_input("Nhập tag cần nối: ");
                append_tag(&mut text, &tag);
                println!("Văn bản sau khi nối tag: {}", text);
            }
            "5" => {
                println!("--- Che từ bằng dấu *** (&mut String) ---");
                let target = read_input("Nhập từ cần che: ");
                censor_word(&mut text, &target);
                println!("Văn bản sau khi che từ: {}", text);
            }
            "6" => {
                // TODO: Demo Move vs Clone!
                // Gọi `into_uppercase_owned(text.clone())` và in bản IN HOA
                // (giữ nguyên `text` gốc nhờ `.clone()`)
                let upper = into_uppercase_owned(text.clone());
                println!("Bản IN HOA (clone): {}", upper);
            }
            "7" => {
                // Demo slice của số (&[i32] và &mut [i32])
                let mut nums = [3, 1, 4, 1, 5, 9];
                println!("Mảng ban đầu: {nums:?}");
                println!("Tổng        : {}", sum_slice(&nums));
                println!("Lớn nhất    : {:?}", max_in_slice(&nums));
                double_in_place(&mut nums);
                println!("Sau khi x2  : {nums:?}");
            }
            "q" | "Q" => {
                println!("Tạm biệt!");
                break;
            }
            _ => {
                println!("Lựa chọn không hợp lệ.");
            }
        }
    }
}

fn print_menu() {
    println!("1. Đổi văn bản hiện tại");
    println!("2. Phân tích văn bản (&str slices)");
    println!("3. Chuẩn hóa khoảng trắng (&mut String)");
    println!("4. Nối thêm tag (&mut String)");
    println!("5. Che từ bằng dấu *** (&mut String)");
    println!("6. Xem bản IN HOA (Clone + Move Ownership)");
    println!("7. Demo slice số (&[i32] & &mut [i32])");
    println!("q. Thoát");
}

fn read_input(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout().flush().expect("failed to flush stdout");

    let mut buffer = String::new();
    io::stdin()
        .read_line(&mut buffer)
        .expect("failed to read line");

    buffer.trim_end_matches(['\r', '\n']).to_string()
}
