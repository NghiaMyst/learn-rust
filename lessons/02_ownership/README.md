# Ownership, Borrowing & Slices

Phân tích

```rust
let s1 = String::from("Hello, Rust");
let s2 = s1;
```

Trong hầu hết các ngôn ngữ lập trình, khi khai báo s1, sẽ coi như một pointer (stack) trỏ vào vùng dữ liệu được cấp phát trên (heap)

Trong câu lệnh thứ 2, ở mỗi ngôn ngữ lập trình sẽ có cách xử lý khác nhau

1. Tạo một pointer s2 và tham chiếu tới cùng vùng dữ liệu
2. Tạo một pointer s2 và một vùng dữ liệu (deep copy) mới 
3. Rust way

Rust way:

- Mỗi gía trị đều có 1 biến làm chủ sở hữu (**owner**)
- Tại một thời điểm **chỉ có 1 chủ sở hữu**
- Khi owner ra khỏi scope ({}), giá trị sẽ bị giải phóng

**Move & Copy**

- Kiểu dữ liệu nằm trên Stack: i32, f64, bool, char, etc

```rust
let x = 10;
let y =  x; // Copy <giá trị> -  cả x, y đều dùng được bình thường
```

- Kiểu dữ liệu nằm trên Heap: String, Vec - Mặc định dùng Move

```rust
let s1 = String::from("Hello, Rust!");
let s2 = s1; // <quyền sở hữu> được MOVE sang s2 - không dùng s1 được nữa!!!
```

**Borrowing**

Chỉ đưa dữ liệu cho hàm đọc hoặc chỉnh sửa và *không chuyển quyền sở hữu*, chúng ta sẽ dùng tham chiếu mượn 

- Immutable borrow (&T) - mượn và đọc
- Mutable borrow (&mut T) - mượn và chỉnh sửa trên đó

Note 1:

- Không giống ký hiệu &x trên C+

Note 2:

Tại cùng 1 thời đỉiể, với một biến dữ liệu, chỉ được phép có:

- Hoặc nhiều tham chiếu chỉ đọc T
- Hoặc duy nhất 1 tham chiếu chỉnh sửa T (&mut)
- Không bao giờ được có vừa đọc vừa ghi

Giải quyết vấn đề của C++/C#

```C#
static void Main() {
    List<int> numbers = new List<int> { 1, 2, 3 };

    foreach (int num in numbers) {
        Console.WriteLine(num);
        if (num == 2) {
            // Lỗi runtime tại dòng này: 
            // InvalidOperationException: Collection was modified; enumeration operation may not execute.
            numbers.Add(4); 
        }
    }
}
```

```C++
int main() {
    std::vector<int> vec = {10, 20};
    vec.reserve(2); // Ép dung lượng tối đa hiện tại chỉ chứa vừa đủ 2 phần tử

    // Lấy tham chiếu (hoặc iterator) trỏ tới phần tử đầu tiên trên Heap
    int& first_item = vec[0]; 
    std::cout << "Truoc khi push_back: " << first_item << "\n"; // In ra 10

    // Thêm phần tử thứ 3 -> Vượt quá capacity (2)
    // Vector xin vùng Heap mới, chép {10, 20, 30} sang và XÓA vùng Heap cũ
    vec.push_back(30); 

    // NGUY HIỂM: first_item vẫn trỏ vào địa chỉ cũ đã bị giải phóng!
    // Kết quả có thể in ra số rác, gây crash (Segfault), hoặc lỗ hổng bảo mật
    std::cout << "Sau khi push_back: " << first_item << "\n"; 

    return 0;
}
```

Rust có thể phát hiện tại compile time

```Rust
let mut nums = vec![1, 2, 3];
let first = &nums[0]; // Mượn chỉ đọc (&i32) -> trỏ vào vùng Heap hiện tại
nums.push(4);         // LỖI BIÊN DỊCH! Cần &mut nums trong khi `first` vẫn còn dùng ở dòng dưới
println!("{first}");
```

**String và &str** (String Slice)

String: Kiểu sở hữu chuỗi trên HEAP, có thể thay đổi kích thước

&str (string slice): gồm con trỏ + độ dài -> không sở hữu, không cấp phát trên RAM

# More details

**Notes**: Borrowing (Mượn) có thể tưởng tượng như có một hợp đồng và hết hợp đồng sẽ quay về chủ sở hữu (ownership)

Phân tích kĩ hơn ví dụ hàm này

```rust
pub fn first_word(s: &str) -> &str {
    match s.find(' ') {
        Some(idx) => &s[..idx],
        None => s,
    }
}

// main
let mut text = String::from("hello rust");
let word = first_word(&text); // word đang cầm "vé mượn" trỏ vào text

text.clear(); // LỖI BIÊN DỊCH! Không được xóa text khi word vẫn đang mượn nó
println!("{}", word);
```

Mượn vào sẽ là mượn vùng dữ liệu, và ý nghĩa của immutable tức là vùng dữ liệu đó sẽ k đc thay đổi. 

Ví dụ trong ví dụ trên -> &s[..idx] không thay đổi vùng nhớ mà chỉ copy con trỏ (thông tin con trỏ + độ dài) trên stack

Khi return thì biến đang cầm value return thì `vùng nhớ của text` cũng không thay đổi được

Khi nào thì lần mượn kết thúc: **Dựa vào vị trí lần cuối cùng được gọi của biến cầm nó**, chứ không phải vị trí cuối của block '}'

-> `Đây là ví dụ cho việc Rust là "compile time" check`