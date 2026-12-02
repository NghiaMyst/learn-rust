//! Thư viện hàm tính toán cho Project 01: Unit Converter CLI.
//!
//! Nhiệm vụ của bạn:
//! Thay toàn bộ `todo!()` bên dưới bằng logic thực tế,
//! sau đó chạy `cargo test -p unit_converter` để kiểm tra.

/// 1 mile = 1.609344 km (chuẩn quốc tế)
pub const KM_PER_MILE: f64 = 1.609_344;

/// 1 pound (lb) = 0.45359237 kg (chuẩn quốc tế)
pub const KG_PER_POUND: f64 = 0.453_592_37;

/// Đổi độ C sang độ F: `F = C * 9 / 5 + 32`
pub fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

/// Đổi độ F sang độ C: `C = (F - 32) * 5 / 9`
pub fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}

/// Đổi km sang mile: `km / KM_PER_MILE`
pub fn km_to_miles(km: f64) -> f64 {
    km / KM_PER_MILE
}

/// Đổi mile sang km: `miles * KM_PER_MILE`
pub fn miles_to_km(miles: f64) -> f64 {
    miles * KM_PER_MILE
}

/// Đổi kg sang pound (lb): `kg / KG_PER_POUND`
pub fn kg_to_pounds(kg: f64) -> f64 {
    kg / KG_PER_POUND
}

/// Đổi pound (lb) sang kg: `pounds * KG_PER_POUND`
pub fn pounds_to_kg(pounds: f64) -> f64 {
    pounds * KG_PER_POUND
}

/// Tính số Fibonacci thứ `n` (fib(0) = 0, fib(1) = 1, fib(2) = 1, ...)
/// Gợi ý: dùng `match` và vòng lặp `for _ in 2..=n` với biến `mut` kiểu `u64`.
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

    const EPS: f64 = 1e-4;

    fn assert_approx_eq(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < EPS,
            "actual = {actual}, expected = {expected}"
        );
    }

    #[test]
    fn test_temperature_conversion() {
        assert_approx_eq(celsius_to_fahrenheit(0.0), 32.0);
        assert_approx_eq(celsius_to_fahrenheit(100.0), 212.0);
        assert_approx_eq(fahrenheit_to_celsius(32.0), 0.0);
        assert_approx_eq(fahrenheit_to_celsius(212.0), 100.0);
        assert_approx_eq(fahrenheit_to_celsius(-40.0), -40.0);
    }

    #[test]
    fn test_distance_conversion() {
        assert_approx_eq(km_to_miles(1.609_344), 1.0);
        assert_approx_eq(km_to_miles(10.0), 6.2137);
        assert_approx_eq(miles_to_km(1.0), 1.609_344);
        assert_approx_eq(miles_to_km(5.0), 8.0467);
    }

    #[test]
    fn test_weight_conversion() {
        assert_approx_eq(kg_to_pounds(1.0), 2.2046);
        assert_approx_eq(pounds_to_kg(1.0), 0.4536);
        assert_approx_eq(pounds_to_kg(10.0), 4.5359);
    }

    #[test]
    fn test_fibonacci() {
        assert_eq!(fibonacci(0), 0);
        assert_eq!(fibonacci(1), 1);
        assert_eq!(fibonacci(2), 1);
        assert_eq!(fibonacci(10), 55);
        assert_eq!(fibonacci(20), 6765);
    }
}
