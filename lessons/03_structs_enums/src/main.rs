//! Bài 03: Structs, Methods, Enums, Option và Pattern Matching.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

impl Rectangle {
    pub fn square(size: f64) -> Self {
        Self {
            width: size,
            height: size,
        }
    }

    pub fn area(&self) -> f64 {
        self.width * self.height
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Circle(f64),
    Rect(Rectangle),
}

impl Shape {
    pub fn area(&self) -> f64 {
        match self {
            Self::Circle(r) => std::f64::consts::PI * r * r,
            Self::Rect(rect) => rect.area(),
        }
    }
}

pub fn safe_divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 { None } else { Some(a / b) }
}

fn main() {
    println!("=== Lesson 03: Structs & Enums ===");

    let sq = Shape::Rect(Rectangle::square(5.0));
    let circle = Shape::Circle(3.0);

    println!("Square area: {:.2}", sq.area());
    println!("Circle area: {:.2}", circle.area());

    if let Some(res) = safe_divide(10.0, 2.0) {
        println!("10 / 2 = {res}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shapes() {
        let sq = Shape::Rect(Rectangle::square(4.0));
        assert!((sq.area() - 16.0).abs() < 1e-9);

        let c = Shape::Circle(1.0);
        assert!((c.area() - std::f64::consts::PI).abs() < 1e-9);
    }

    #[test]
    fn test_safe_divide() {
        assert_eq!(safe_divide(10.0, 2.0), Some(5.0));
        assert_eq!(safe_divide(10.0, 0.0), None);
    }
}
