# Struct

Struct không có class và kế thừa class - Rust sẽ chia thành dữ liệu *Struct* và hành vi *Impl*

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rectangle 
{
    pub width: f64;
    pub height: f64;
}
```

Hành vi (Impl) sẽ có các loại

- `Associated function`: static giống c# hay python
- `Method`: thông qua self + '.'
    - &self mượn chỉ đọc ~ rect.area();
    - &mut self mượn để `thay đổi field` bên trong struct;
    - self ~ quyền sở hữu

# Enums

Trong Rust, enum là `Tagged Union`, có thể gồm nhiều kiểu dữ liệu ~ cũng có khối impl riêng giống Struct

```rust
pub enum Shape {
    Circle(f64),
    Rect(Rectangle)
}
```

# Option<T>, match, if let

Thực chất Option T là một enum

```rust
enum Option<T> {
    Some<T>,
    None
}
```