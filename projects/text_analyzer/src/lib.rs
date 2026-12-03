//! Thư viện cho Project 02: Text Analyzer & Slice Toolkit.
//!
//! Mục tiêu thực hành toàn diện Bài 02:
//! 1. Immutable borrowing (`&str`) & phân biệt UTF-8 bytes vs chars
//! 2. String slices (`&str`) trả về trực tiếp (zero-copy)
//! 3. Mutable borrowing (`&mut String`) sửa dữ liệu tại chỗ
//! 4. Slice của số (`&[i32]`, `&mut [i32]`)
//! 5. Ownership transfer (`String -> String`)
//!
//! Chạy test bằng: `cargo test -p text_analyzer`

// ============================================================================
// NHÓM 1: Immutable Borrowing (&str) & UTF-8
// ============================================================================

/// Trả về độ dài theo số BYTE của chuỗi UTF-8.
/// Lưu ý: tiếng Việt có dấu thường chiếm 2-3 bytes mỗi ký tự!
pub fn byte_len(s: &str) -> usize {
    s.len()
}

/// Trả về số KÝ TỰ (Unicode scalar values) thực tế trong chuỗi.
pub fn char_count(s: &str) -> usize {
    s.chars().count()
}

/// Đếm số từ trong chuỗi (tách bởi bất kỳ khoảng trắng nào: space, tab, newline).
pub fn word_count(s: &str) -> usize {
    let mut count = 0;
    let mut in_word = false;
    let chars = s.chars();

    for c in chars {
        if c.is_whitespace() {
            in_word = false;
        } else if !in_word {
            in_word = true;
            count += 1;
        }
    }

    count
    // todo!("Đếm số từ (gợi ý: s.split_whitespace().count())")
}

/// Đếm số dòng trong chuỗi (tự động xử lý chuẩn cả `\n` Linux và `\r\n` Windows).
/// Chuỗi rỗng `""` có 0 dòng.
pub fn line_count(s: &str) -> usize {
    s.lines().count()
}

// ============================================================================
// NHÓM 2: String Slices (&str -> &str) — Zero-copy
// ============================================================================

/// Lấy từ đầu tiên trong chuỗi (bỏ qua khoảng trắng đầu nếu có).
/// Nếu chuỗi rỗng hoặc toàn khoảng trắng, trả về `""`.
pub fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

/// Lấy từ cuối cùng trong chuỗi. Nếu không có từ nào, trả về `""`.
pub fn last_word(s: &str) -> &str {
    s.split_whitespace().last().unwrap_or("")
}

/// Tìm từ dài nhất theo SỐ KÝ TỰ (không phải số byte).
/// Nếu có nhiều từ dài bằng nhau, giữ từ xuất hiện đầu tiên.
/// Nếu chuỗi không có từ nào, trả về `""`.
pub fn longest_word(s: &str) -> &str {
    let mut slices = s.split_whitespace();
    let mut longest = slices.next();

    for word in slices {
        if word.chars().count() > longest.unwrap_or("").chars().count() {
            longest = Some(word);
        }
    }
    longest.unwrap_or("")
}

/// Trích xuất đoạn văn bản nằm bên trong cặp ngoặc vuông `[...]` đầu tiên.
/// Ví dụ: `"ERROR [404] not found"` -> `Some("404")`.
/// Nếu không có `[` hoặc không có `]` sau `[`, trả về `None`.
pub fn extract_in_brackets(s: &str) -> Option<&str> {
    if let Some(idx) = s.find('[') {
        if let Some(idx_res) = s[idx + 1..].find(']') {
            Some(&s[idx + 1..idx + 1 + idx_res])
        } else {
            None
        }
    } else {
        None
    }
}

// ============================================================================
// NHÓM 3: Mutable Borrowing (&mut String) — Sửa trực tiếp trên biến gốc
// ============================================================================

/// Chuẩn hóa khoảng trắng: bỏ khoảng trắng thừa ở đầu/cuối và gom nhiều khoảng trắng
/// liên tiếp thành đúng 1 dấu cách `" "`.
/// Ví dụ: `"   xin   chào\tRust  \n "` -> `"xin chào Rust"`
pub fn normalize_whitespace(s: &mut String) {
    *s = s.split_whitespace().collect::<Vec<&str>>().join(" ");
}

/// Nối thêm `tag` vào cuối `s`.
/// Nếu `s` chưa rỗng, thêm 1 dấu cách `" "` trước khi nối `tag`.
pub fn append_tag(s: &mut String, tag: &str) {
    if !s.is_empty() {
        s.push(' ');
        s.push_str(tag);
    } else {
        s.push_str(tag);
    }
}

/// Che từ `target` trong `s` bằng dấu `*` (số lượng dấu `*` bằng số ký tự của `target`).
/// Nếu `target` rỗng thì không làm gì cả.
/// Ví dụ: `s = "rust is fun"`, `target = "fun"` -> `"rust is ***"`.
pub fn censor_word(s: &mut String, target: &str) {
    if target.is_empty() {
        return;
    }
    let stars = "*".repeat(target.chars().count());

    // while let Some(idx) = s.find(target) {
    //     s.replace_range(idx..idx + target.len(), &stars);
    // }

    *s = s.replace(target, &stars);
}

// ============================================================================
// NHÓM 4: Slice của số (&[i32] và &mut [i32])
// ============================================================================

/// Tính tổng tất cả phần tử trong slice `&[i32]`.
pub fn sum_slice(nums: &[i32]) -> i32 {
    let mut total = 0;
    for &n in nums {
        total += n;
    }
    total
}

/// Tìm giá trị lớn nhất trong slice `&[i32]`. Trả về `None` nếu slice rỗng.
pub fn max_in_slice(nums: &[i32]) -> Option<i32> {
    if nums.is_empty() {
        return None;
    }

    let mut max = nums[0];
    for &n in nums {
        if n > max {
            max = n;
        }
    }
    Some(max)
}

/// Nhân đôi từng phần tử NGAY TẠI CHỖ trên slice khả biến `&mut [i32]`.
pub fn double_in_place(nums: &mut [i32]) {
    for n in nums {
        *n *= 2;
    }
}

// ============================================================================
// NHÓM 5: Ownership Transfer (nhận String, trả lại String)
// ============================================================================

/// Nhận quyền sở hữu `String`, chuyển toàn bộ sang chữ IN HOA và trả lại `String` mới.
/// (Chú ý: caller sau khi gọi hàm này sẽ không dùng lại được biến gốc trừ khi `.clone()`).
pub fn into_uppercase_owned(s: String) -> String {
    s.to_uppercase()
}

// ============================================================================
// UNIT TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_utf8_len_and_counts() {
        let viet = "Xin chào";
        // 'à' trong UTF-8 chiếm 2 bytes -> tổng 9 bytes, nhưng chỉ có 8 ký tự
        assert_eq!(byte_len(viet), 9);
        assert_eq!(char_count(viet), 8);
        assert_eq!(word_count(viet), 2);

        let multiline_win = "dòng 1\r\ndòng 2\r\ndòng 3";
        let multiline_linux = "dòng 1\ndòng 2\ndòng 3";
        assert_eq!(line_count(multiline_win), 3);
        assert_eq!(line_count(multiline_linux), 3);
        assert_eq!(line_count(""), 0);
    }

    #[test]
    fn test_string_slices() {
        assert_eq!(first_word("   hello   rust  "), "hello");
        assert_eq!(first_word("   "), "");
        assert_eq!(last_word("   hello   rust  "), "rust");
        assert_eq!(last_word(""), "");

        // "chào" (4 chars, 5 bytes) vs "rust" (4 chars, 4 bytes) -> bằng số char, giữ từ đầu tiên!
        assert_eq!(longest_word("xin chào rustacean"), "rustacean");
        assert_eq!(longest_word("chào rust"), "chào");
        assert_eq!(longest_word("   "), "");
    }

    #[test]
    fn test_extract_in_brackets() {
        assert_eq!(extract_in_brackets("ERROR [404] Not Found"), Some("404"));
        assert_eq!(extract_in_brackets("[INFO] Server started"), Some("INFO"));
        assert_eq!(extract_in_brackets("no brackets here"), None);
        assert_eq!(extract_in_brackets("unclosed [bracket"), None);
        assert_eq!(extract_in_brackets("wrong ]order["), None);
    }

    #[test]
    fn test_mutable_borrowing_strings() {
        let mut s = String::from("   xin   chào\tRust  \n ");
        normalize_whitespace(&mut s);
        assert_eq!(s, "xin chào Rust");

        let mut tags = String::new();
        append_tag(&mut tags, "#rust");
        append_tag(&mut tags, "#learn");
        assert_eq!(tags, "#rust #learn");

        let mut msg = String::from("học rust rất vui, rust rất nhanh");
        censor_word(&mut msg, "rust");
        assert_eq!(msg, "học **** rất vui, **** rất nhanh");

        censor_word(&mut msg, "");
        assert_eq!(msg, "học **** rất vui, **** rất nhanh");
    }

    #[test]
    fn test_number_slices() {
        let arr = [1, 2, 3, 4, 5];
        assert_eq!(sum_slice(&arr), 15);
        assert_eq!(sum_slice(&arr[1..4]), 9); // slice con: [2, 3, 4]
        assert_eq!(max_in_slice(&arr), Some(5));
        assert_eq!(max_in_slice(&[]), None);

        let mut data = vec![10, 20, 30];
        double_in_place(&mut data);
        assert_eq!(data, vec![20, 40, 60]);
    }

    #[test]
    fn test_ownership_transfer() {
        let original = String::from("xin chào rust");
        let upper = into_uppercase_owned(original.clone());
        // Nhờ .clone(), biến `original` vẫn còn sống để kiểm tra
        assert_eq!(original, "xin chào rust");
        assert_eq!(upper, "XIN CHÀO RUST");
    }
}
