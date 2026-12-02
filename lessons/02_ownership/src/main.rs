//! Bài 02: Ownership, Move, Borrowing (&T, &mut T) và Slices.

fn main() {
    println!("=== Lesson 02: Ownership & Borrowing ===");

    // Move semantics với String (heap-allocated)
    let s1 = String::from("hello rust");
    let s2 = s1; // s1 đã được move sang s2

    // Borrowing (immutable reference)
    let len = string_length(&s2);
    println!("'{s2}' has length {len}");

    // Mutable borrowing
    let mut greeting = String::from("Xin chào");
    append_world(&mut greeting);
    println!("After mut borrow: {greeting}");

    // String slice (&str)
    let first: &str = first_word(&s2);
    println!("First word of '{s2}' is '{first}'");
}

pub fn string_length(s: &str) -> usize {
    s.len()
}

pub fn append_world(s: &mut String) {
    s.push_str(", Rust!");
}

pub fn first_word(s: &str) -> &str {
    match s.find(' ') {
        Some(idx) => &s[..idx],
        None => s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_append_world() {
        let mut s = String::from("Hello");
        append_world(&mut s);
        assert_eq!(s, "Hello, Rust!");
    }

    #[test]
    fn test_first_word() {
        assert_eq!(first_word("hello world"), "hello");
        assert_eq!(first_word("rust"), "rust");
        assert_eq!(first_word(""), "");
    }
}
