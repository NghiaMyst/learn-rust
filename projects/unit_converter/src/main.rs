//! Project 01: Unit Converter CLI (tương thích Linux & Windows).
//!
//! Chạy thử bằng lệnh: `cargo run -p unit_converter`

use std::io::{self, Write};
use unit_converter::{
    celsius_to_fahrenheit, fahrenheit_to_celsius, fibonacci, kg_to_pounds, km_to_miles,
    miles_to_km, pounds_to_kg,
};

fn main() {
    println!("=== Unit Converter CLI ===");

    loop {
        print_menu();

        let choice = read_input("Chọn chức năng (1-7 hoặc q để thoát): ");

        // Nhiệm vụ của bạn:
        // Hoàn thiện các nhánh `match` bên dưới (mình làm mẫu nhánh "1" và "q").
        match choice.as_str() {
            "1" => {
                if let Some(c) = read_f64("Nhập độ °C: ") {
                    println!("=> {c:.2}°C = {:.2}°F", celsius_to_fahrenheit(c));
                }
            }
            "2" => {
                if let Some(c) = read_f64("Nhập độ F: ") {
                    println!("=> {c:.2}F = {:.2}C", fahrenheit_to_celsius(c));
                }
            }
            "3" => {
                if let Some(c) = read_f64("Nhập km: ") {
                    print!("=> {c:.2}km = {:.2} miles", km_to_miles(c));
                }
            }
            "4" => {
                if let Some(c) = read_f64("Nhập miles: ") {
                    print!("=> {c:.2} miles = {:.2} km", miles_to_km(c));
                }
            }
            "5" => {
                if let Some(c) = read_f64("Nhập kg: ") {
                    print!("=> {c:.2} kg = {:.2} pounds", kg_to_pounds(c));
                }
            }
            "6" => {
                if let Some(c) = read_f64("Nhập pounds: ") {
                    print!("=> {c:.2} pound(s) = {:.2} kg", pounds_to_kg(c));
                }
            }
            "7" => {
                if let Some(c) = read_u32("Nhập số nguyên: ") {
                    print!("=> số fibonacci thứ {c} là {}", fibonacci(c));
                }
            }
            "q" | "Q" => {
                println!("Tạm biệt!");
                break;
            }
            _ => {
                println!("Lựa chọn không hợp lệ, vui lòng thử lại.");
            }
        }
    }
}

fn print_menu() {
    println!();
    println!("1. °C  -> °F");
    println!("2. °F  -> °C");
    println!("3. km  -> mile");
    println!("4. mile -> km");
    println!("5. kg  -> lb");
    println!("6. lb  -> kg");
    println!("7. Tính Fibonacci(n)");
    println!("q. Thoát");
}

/// Đọc 1 dòng từ bàn phím và bỏ khoảng trắng / ký tự xuống dòng (`\n` trên Linux, `\r\n` trên Windows).
fn read_input(prompt: &str) -> String {
    print!("{prompt}");
    // Flush stdout để prompt hiện ra ngay trước khi chờ nhập
    io::stdout().flush().expect("failed to flush stdout");

    let mut buffer = String::new();
    io::stdin()
        .read_line(&mut buffer)
        .expect("failed to read line");

    buffer.trim().to_string()
}

/// Đọc một số thực `f64` an toàn (nhập sai sẽ báo lỗi thay vì crash).
fn read_f64(prompt: &str) -> Option<f64> {
    let raw = read_input(prompt);
    match raw.parse::<f64>() {
        Ok(num) => Some(num),
        Err(_) => {
            println!("'{raw}' không phải là số hợp lệ!");
            None
        }
    }
}

/// Đọc một số nguyên không dấu `u32` an toàn.
fn read_u32(prompt: &str) -> Option<u32> {
    let raw = read_input(prompt);
    match raw.parse::<u32>() {
        Ok(num) => Some(num),
        Err(_) => {
            println!("'{raw}' không phải là số nguyên không âm hợp lệ!");
            None
        }
    }
}
