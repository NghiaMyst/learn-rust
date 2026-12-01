//! Bài 01: Biến, kiểu dữ liệu, hàm và control flow.

fn main() {
    println!("=== Lesson 01: Basics ===");
    println!(
        "Running on OS: {} ({})",
        std::env::consts::OS,
        std::env::consts::ARCH
    );

    // Biến mặc định là immutable; dùng `mut` để cho phép thay đổi
    let mut counter = 1;
    counter += 1;

    // Shadowing: khai báo lại biến cùng tên (có thể đổi kiểu)
    let value = "42";
    let value: i32 = value.parse().expect("valid integer");

    println!("counter = {counter}, parsed value = {value}");
    println!("100°C = {:.1}°F", celsius_to_fahrenheit(100.0));
    println!("fib(10) = {}", fibonacci(10));
}

pub fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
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
