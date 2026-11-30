//! # 001: Send and Sync Traits (সেন্ড এবং সিঙ্ক মার্কার ট্রেইট)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এর "Fearless Concurrency"-র মূল ভিত্তি হলো `Send` ও `Sync` auto-traits।
//! - Compile-time-এ Data Race আটকানোর জন্য compiler এই দুটি মার্কার ট্রেইট যাচাই করে।
//!
//! ## Core Concepts:
//! - **`Send`**: কোনো টাইপের ownership এক thread থেকে অন্য thread-এ নিরাপদে পাঠানো গেলে তা `Send` (যেমন `String`, `Vec<T>`, `Arc<T>`; কিন্তু `Rc<T>` `Send` নয়)।
//! - **`Sync`**: একাধিক thread থেকে একইসাথে `&T` (shared reference) ব্যবহার করা নিরাপদ হলে তা `Sync` (`T: Sync` মানে `&T: Send`; যেমন `Mutex<T>`, `AtomicUsize`; কিন্তু `RefCell<T>` `Sync` নয়)।

use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread;

/// Compile-time trait assertion helper: কোনো টাইপ Send + Sync কিনা তা compile-time-এ যাচাই করে।
fn assert_send_sync<T: Send + Sync>() {}
fn assert_send<T: Send>() {}

#[derive(Debug)]
pub struct ThreadSafeConfig {
    pub workers: usize,
    pub endpoint: String,
}

fn main() {
    // Compile-time যাচাই: ThreadSafeConfig স্বয়ংক্রিয়ভাবে Send + Sync
    assert_send_sync::<ThreadSafeConfig>();
    assert_send::<Mutex<i32>>();
    assert_send_sync::<Arc<Mutex<Vec<i32>>>>();

    let shared = Arc::new(Mutex::new(vec!["init".to_string()]));
    let mut handles = Vec::new();

    for i in 0..3 {
        let cloned = Arc::clone(&shared);
        handles.push(thread::spawn(move || {
            let mut guard = cloned.lock().unwrap();
            guard.push(format!("worker-{}", i));
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    println!("Shared state: {:?}", *shared.lock().unwrap());

    // `Rc<i32>` Send নয় কারণ এর reference count non-atomic:
    let _local_rc = Rc::new(42);
    // নিচের কোড compile হবে না:
    // thread::spawn(move || println!("{}", _local_rc));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_send_sync_guarantees() {
        assert_send_sync::<ThreadSafeConfig>();
        assert_send_sync::<Arc<i32>>();
        assert_send_sync::<Mutex<String>>();
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. ইন্টারভিউ প্রশ্ন: "`Mutex<Rc<i32>>` কি `Send`?" -> উত্তর: না! কারণ `Mutex<T>` কেবল তখনই `Send`
//    হয় যখন ভেতরের `T: Send` হয়; `Rc` যেহেতু `!Send`, তাই `Mutex<Rc<i32>>`-ও `!Send`।
// 2. `T: Sync` <=> `&T: Send` — এই সম্পর্কটি অবশ্যই মুখস্থ ও স্পষ্ট বুঝে রাখবেন।
