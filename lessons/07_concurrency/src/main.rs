//! Bài 07: Concurrency với Threads, Channels (mpsc) và Arc<Mutex<T>>.

use std::sync::{Arc, Mutex, mpsc};
use std::thread;

pub fn parallel_sum(chunks: Vec<Vec<i32>>) -> i32 {
    let (tx, rx) = mpsc::channel();

    for chunk in chunks {
        let sender = tx.clone();
        thread::spawn(move || {
            let partial: i32 = chunk.into_iter().sum();
            sender.send(partial).expect("receiver should still exist");
        });
    }
    drop(tx); // Đóng sender gốc để vòng lặp `rx` kết thúc khi các worker xong

    rx.into_iter().sum()
}

pub fn increment_counter_concurrently(threads: usize, increments_per_thread: usize) -> usize {
    let counter = Arc::new(Mutex::new(0_usize));
    let mut handles = Vec::with_capacity(threads);

    for _ in 0..threads {
        let counter_ref = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..increments_per_thread {
                let mut guard = counter_ref.lock().expect("mutex should not be poisoned");
                *guard += 1;
            }
        }));
    }

    for handle in handles {
        handle.join().expect("worker thread panicked");
    }

    *counter.lock().expect("mutex should not be poisoned")
}

fn main() {
    println!("=== Lesson 07: Concurrency ===");

    let total = parallel_sum(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]);
    println!("Parallel sum = {total}");

    let count = increment_counter_concurrently(4, 1_000);
    println!("Concurrent counter (4 x 1000) = {count}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parallel_sum() {
        let total = parallel_sum(vec![vec![1, 2, 3], vec![4, 5], vec![6]]);
        assert_eq!(total, 21);
    }

    #[test]
    fn test_increment_counter_concurrently() {
        assert_eq!(increment_counter_concurrently(4, 500), 2_000);
    }
}
