//! Bài 06: Closures và Iterators (zero-cost abstractions).

pub fn sum_of_even_squares(nums: &[i32]) -> i32 {
    nums.iter()
        .copied()
        .filter(|n| n % 2 == 0)
        .map(|n| n * n)
        .sum()
}

pub fn apply_twice<F>(x: i32, f: F) -> i32
where
    F: Fn(i32) -> i32,
{
    f(f(x))
}

fn main() {
    println!("=== Lesson 06: Iterators & Closures ===");

    let data = [1, 2, 3, 4, 5, 6];
    println!(
        "Sum of even squares of {data:?} = {}",
        sum_of_even_squares(&data)
    );

    let double = |x| x * 2;
    println!("apply_twice(3, double) = {}", apply_twice(3, double));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum_of_even_squares() {
        assert_eq!(sum_of_even_squares(&[1, 2, 3, 4, 5, 6]), 4 + 16 + 36);
        assert_eq!(sum_of_even_squares(&[1, 3, 5]), 0);
    }

    #[test]
    fn test_apply_twice() {
        assert_eq!(apply_twice(5, |x| x + 3), 11);
    }
}
