//! Thư viện cho Project 03: Task Board & State Machine.
//!
//! Mục tiêu thực hành Bài 03:
//! 1. `struct` + `impl` (associated functions, `&self`, `&mut self`)
//! 2. `enum` đơn giản (`Priority`) và `enum` mang dữ liệu (`Status`)
//! 3. Pattern matching (`match`, `if let`, `matches!`)
//! 4. `Option<T>`, `Option<&T>`, `Option<&mut T>`
//!
//! Chạy test bằng: `cargo test -p task_board`

/// Mức độ ưu tiên của một Task.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    Low,
    Medium,
    High,
}

impl Priority {
    /// Trả về nhãn hiển thị dạng chữ in hoa: `"LOW"`, `"MEDIUM"`, `"HIGH"`.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Low => "LOW",
            Self::Medium => "MEDIUM",
            Self::High => "HIGH",
        }
    }

    /// Parse chuỗi người dùng nhập (không phân biệt hoa/thường) thành `Option<Priority>`.
    /// Hỗ trợ: `"low"` / `"l"`, `"medium"` / `"med"` / `"m"`, `"high"` / `"h"`.
    pub fn from_input(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "low" | "l" => Some(Self::Low),
            "medium" | "med" | "m" => Some(Self::Medium),
            "high" | "h" => Some(Self::High),
            _ => None,
        }
    }
}

/// Trạng thái của Task — ví dụ điển hình về `enum` mang dữ liệu trong Rust!
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Todo,
    InProgress { percent: u8 },
    Blocked(String),
    Done,
}

impl Status {
    /// Trả về chuỗi mô tả trạng thái:
    /// - `Todo` => `"Todo"`
    /// - `InProgress { percent }` => `"InProgress (40%)"`
    /// - `Blocked(reason)` => `"Blocked: <reason>"`
    /// - `Done` => `"Done"`
    pub fn label(&self) -> String {
        match self {
            Self::Todo => "Todo".to_string(),
            Self::InProgress { percent } => format!("InProgress ({percent}%)"),
            Self::Blocked(reason) => format!("Blocked: {reason}"),
            Self::Done => "Done".to_string(),
        }
    }

    /// Trả về `true` nếu trạng thái là `Status::Done`.
    pub fn is_done(&self) -> bool {
        matches!(self, Self::Done)
    }
}

/// Đại diện cho một công việc trên bảng.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub priority: Priority,
    pub status: Status,
}

impl Task {
    /// Associated function (constructor): tạo Task mới với trạng thái mặc định `Status::Todo`.
    pub fn new(id: u32, title: String, priority: Priority) -> Self {
        Self {
            id,
            title,
            priority,
            status: Status::Todo,
        }
    }

    /// Bắt đầu làm task: nếu chưa `Done`, chuyển sang `Status::InProgress { percent: 0 }`.
    pub fn start(&mut self) {
        if !self.status.is_done() {
            self.status = Status::InProgress { percent: 0 };
        }
    }

    /// Cập nhật tiến độ:
    /// - Nếu `percent >= 100` -> tự chuyển sang `Status::Done`
    /// - Ngược lại -> `Status::InProgress { percent }`
    pub fn update_progress(&mut self, percent: u8) {
        if percent >= 100 {
            self.status = Status::Done;
        } else {
            self.status = Status::InProgress { percent };
        }
    }

    /// Đánh dấu task bị chặn kèm lý do.
    pub fn block(&mut self, reason: String) {
        self.status = Status::Blocked(reason);
    }

    /// Đánh dấu hoàn thành task.
    pub fn complete(&mut self) {
        self.status = Status::Done;
    }

    /// Task có thể làm tiếp được nếu đang ở `Todo` hoặc `InProgress { .. }`.
    pub fn is_actionable(&self) -> bool {
        matches!(self.status, Status::Todo | Status::InProgress { .. })
    }

    /// Chuỗi tóm tắt 1 dòng, ví dụ: `"[#1] [HIGH] Học Structs - InProgress (50%)"`
    pub fn summary(&self) -> String {
        format!(
            "[#{}] [{}] {} - {}",
            self.id,
            self.priority.label(),
            self.title,
            self.status.label()
        )
    }
}

/// Bảng quản lý danh sách Task.
#[derive(Debug, Default)]
pub struct TaskBoard {
    tasks: Vec<Task>,
    next_id: u32,
}

impl TaskBoard {
    /// Tạo `TaskBoard` rỗng, `next_id` bắt đầu từ `1`.
    pub fn new() -> Self {
        Self {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    /// Thêm task mới vào bảng, tự tăng `next_id`, và trả về `id` của task vừa tạo.
    pub fn add_task(&mut self, title: String, priority: Priority) -> u32 {
        let id = self.next_id;
        self.tasks.push(Task::new(id, title, priority));
        self.next_id += 1;
        id
    }

    /// Trả về slice chỉ đọc chứa tất cả task hiện có.
    pub fn all_tasks(&self) -> &[Task] {
        &self.tasks
    }

    /// Tìm task theo `id` (mượn chỉ đọc `Option<&Task>`).
    pub fn find(&self, id: u32) -> Option<&Task> {
        self.tasks.iter().find(|t| t.id == id)
    }

    /// Tìm task theo `id` (mượn khả biến `Option<&mut Task>` để sửa trạng thái).
    pub fn find_mut(&mut self, id: u32) -> Option<&mut Task> {
        self.tasks.iter_mut().find(|t| t.id == id)
    }

    /// Đếm số lượng task đã hoàn thành (`Status::Done`).
    pub fn count_done(&self) -> usize {
        self.tasks.iter().filter(|t| t.status.is_done()).count()
    }

    /// Xóa task theo `id` và trả về ownership của `Task` vừa xóa (hoặc `None` nếu không thấy).
    pub fn remove(&mut self, id: u32) -> Option<Task> {
        let pos = self.tasks.iter().position(|t| t.id == id)?;
        Some(self.tasks.remove(pos))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_priority() {
        assert_eq!(Priority::Low.label(), "LOW");
        assert_eq!(Priority::Medium.label(), "MEDIUM");
        assert_eq!(Priority::High.label(), "HIGH");

        assert_eq!(Priority::from_input("high"), Some(Priority::High));
        assert_eq!(Priority::from_input("  M "), Some(Priority::Medium));
        assert_eq!(Priority::from_input("l"), Some(Priority::Low));
        assert_eq!(Priority::from_input("urgent"), None);
    }

    #[test]
    fn test_task_state_machine() {
        let mut task = Task::new(1, String::from("Học Rust"), Priority::High);
        assert_eq!(task.status, Status::Todo);
        assert!(task.is_actionable());
        assert_eq!(task.summary(), "[#1] [HIGH] Học Rust - Todo");

        task.start();
        assert_eq!(task.status, Status::InProgress { percent: 0 });
        assert!(task.is_actionable());

        task.update_progress(60);
        assert_eq!(task.status, Status::InProgress { percent: 60 });
        assert_eq!(task.status.label(), "InProgress (60%)");

        task.block(String::from("Chờ review PR"));
        assert_eq!(task.status, Status::Blocked(String::from("Chờ review PR")));
        assert_eq!(task.status.label(), "Blocked: Chờ review PR");
        assert!(!task.is_actionable());

        task.update_progress(100);
        assert_eq!(task.status, Status::Done);
        assert!(task.status.is_done());
        assert!(!task.is_actionable());

        // Đã Done thì gọi start() không quay lại InProgress nữa
        task.start();
        assert_eq!(task.status, Status::Done);
    }

    #[test]
    fn test_task_board_crud() {
        let mut board = TaskBoard::new();
        let id1 = board.add_task(String::from("Đọc Bài 03"), Priority::High);
        let id2 = board.add_task(String::from("Làm Project 03"), Priority::Medium);

        assert_eq!(id1, 1);
        assert_eq!(id2, 2);
        assert_eq!(board.all_tasks().len(), 2);
        assert_eq!(board.count_done(), 0);

        // Mượn &mut Task để cập nhật trạng thái trực tiếp trong board
        if let Some(t) = board.find_mut(id1) {
            t.complete();
        }
        assert_eq!(board.count_done(), 1);
        assert_eq!(board.find(id1).unwrap().status, Status::Done);
        assert_eq!(board.find(999), None);

        // Xóa task trả về ownership
        let removed = board.remove(id2);
        assert!(removed.is_some());
        assert_eq!(removed.unwrap().title, "Làm Project 03");
        assert_eq!(board.all_tasks().len(), 1);
        assert_eq!(board.remove(id2), None);
    }
}
