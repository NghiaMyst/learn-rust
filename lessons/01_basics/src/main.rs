//! Bài 01: Biến, kiểu dữ liệu, hàm và control flow.

// ? Entry point tương tự C/C++/Java
fn main() {
    println!("=== Lesson 01: Basics ===");
    println!(
        "Running on OS: {} ({})",
        std::env::consts::OS,
        std::env::consts::ARCH
    );

    // Biến mặc định là immutable (không sửa được) (khác với mặc định của các ngôn ngữ khác)
    // let, mut, const
    let _x = 5; // immutable
    const MAX_POINTS: u32 = 100_000; // constant, naming convertion: SCREAMING_SNAKE_CASE
    let mut counter = 1; // mutable
    counter += 1; // counter = counter + 1;

    // Shadowing: khai báo lại biến cùng tên (có thể đổi kiểu)
    let value = "42";
    let value: i32 = value.parse().expect("valid integer"); // still immutable

    println!("counter = {counter}, parsed value = {value}");
    println!("MAX_POINTS = {MAX_POINTS}");
    println!("100°C = {:.1}°F", celsius_to_fahrenheit(100.0));
    println!("fib(10) = {}", fibonacci(10));
}

// Các kiểu dữ liệu cơ bản
// Scalar (đơn trị)
// Số nguyên có dấu: i8, i16, i32 (mặc định), i64, i128, isize
// Số nguyên không dấu: u8, u16, u32, u64, u128, usize (index, collection)
// Số thực: f32, f64 (mặc định)
// Logic và Ký tự: bool, char (4 bytes, Unicode, Icon)
// Có thể sử dụng _ để phân tách các chữ số cho dễ đọc

// Compound (hợp trị)
// Tuple: (i32, f64, u8) - có thể chứa nhiều kiểu
// Array: [i32; 5] - tất cả các phần tử cùng kiểu,

pub fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0 // không return, không có dấu; 
}

pub fn fibonacci(n: u32) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => {
            let (mut a, mut b) = (0_u64, 1_u64);
            for _ in 2..=n {
                let next = a + b;
                a = b;
                b = next;
            }
            b
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_celsius_to_fahrenheit() {
        assert!((celsius_to_fahrenheit(0.0) - 32.0).abs() < f64::EPSILON);
        assert!((celsius_to_fahrenheit(100.0) - 212.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_fibonacci() {
        assert_eq!(fibonacci(0), 0);
        assert_eq!(fibonacci(1), 1);
        assert_eq!(fibonacci(10), 55);
    }
}
