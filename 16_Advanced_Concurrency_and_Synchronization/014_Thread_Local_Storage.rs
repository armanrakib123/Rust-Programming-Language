//! # 014: Thread-Local Storage (`thread_local!`)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - প্রতিটি thread-এর নিজস্ব isolated state (যেমন RNG, request-scoped trace ID, thread-local
//!   buffer pool, বা memory allocator cache) রাখলে কোনো `Mutex` বা atomic contention লাগে না!
//!
//! ## Core Concepts:
//! - `thread_local! { static FOO: RefCell<T> = ...; }` দিয়ে প্রতিটি OS thread-এর জন্য আলাদা কপি তৈরি হয়।
//! - Thread শেষ হলে সেই thread-এর local data স্বয়ংক্রিয়ভাবে drop হয়।

use std::cell::RefCell;
use std::thread;

thread_local! {
    /// প্রতিটি thread-এর নিজস্ব isolated request counter (lock ছাড়াই mutable!)
    static THREAD_OPS: RefCell<u32> = const { RefCell::new(0) };
}

fn record_op(delta: u32) -> u32 {
    THREAD_OPS.with(|cell| {
        let mut val = cell.borrow_mut();
        *val += delta;
        *val
    })
}

fn main() {
    record_op(10); // Main thread-এর নিজস্ব copy = 10

    let t1 = thread::spawn(|| {
        assert_eq!(record_op(5), 5);
        assert_eq!(record_op(3), 8);
        8
    });

    let t2 = thread::spawn(|| {
        assert_eq!(record_op(100), 100);
        100
    });

    println!("t1 local ops: {}, t2 local ops: {}", t1.join().unwrap(), t2.join().unwrap());
    println!("main local ops (unchanged!): {}", record_op(0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_thread_local_isolation() {
        let h1 = thread::spawn(|| record_op(7));
        let h2 = thread::spawn(|| record_op(9));
        assert_eq!(h1.join().unwrap(), 7);
        assert_eq!(h2.join().unwrap(), 9);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Async Rust (`tokio`) Warning: Async task এক thread থেকে অন্য thread-এ migrate হতে পারে
//    (work-stealing), তাই async কোডে `.await` জুড়ে `thread_local!` ব্যবহার করলে bug হয়!
//    Tokio-তে এর বদলে `tokio::task_local!` ব্যবহার করতে হয়।
