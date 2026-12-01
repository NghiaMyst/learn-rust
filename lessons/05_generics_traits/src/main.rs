//! Bài 05: Generics, Traits, Trait Bounds và Lifetimes.

pub trait Summary {
    fn summarize(&self) -> String;
}

pub struct Article {
    pub title: String,
    pub author: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("{} by {}", self.title, self.author)
    }
}

pub fn largest<T: PartialOrd>(items: &[T]) -> Option<&T> {
    let mut best = items.first()?;
    for item in &items[1..] {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

/// Lifetime `'a` đảm bảo slice trả về sống ít nhất bằng lifetime ngắn nhất của hai tham số.
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("=== Lesson 05: Generics, Traits & Lifetimes ===");

    let article = Article {
        title: String::from("Learning Rust"),
        author: String::from("NghiaMyst"),
    };
    println!("Summary: {}", article.summarize());

    let nums = [10, 42, 7, 99, 23];
    println!("Largest number: {:?}", largest(&nums));
    println!("Longest str: {}", longest("rust", "ownership"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_largest() {
        assert_eq!(largest(&[3, 9, 2]), Some(&9));
        assert_eq!(largest::<i32>(&[]), None);
    }

    #[test]
    fn test_longest() {
        assert_eq!(longest("abc", "defg"), "defg");
        assert_eq!(longest("same", "size"), "same");
    }
}
