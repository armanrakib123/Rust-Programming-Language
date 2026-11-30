//! # 011: Thread Panic Handling & Mutex Poisoning (থ্রেড প্যানিক হ্যান্ডলিং ও মিউটেক্স পয়জনিং)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! একটি worker thread-এ অপ্রত্যাশিত panic (যেমন invalid input-এ `unwrap()` বা arithmetic overflow)
//! ঘটলে যেন পুরো server process crash না করে, সেজন্য **Fault Isolation** দরকার।
//! Rust-এ একটি thread panic করলে সেটি শুধু সেই thread-টির stack unwind করে; `JoinHandle::join()`
//! caller-কে `Err(...)` দেয় যাতে parent thread gracefully recover বা restart করতে পারে।
//!
//! ## Core Concepts:
//! - **Panic Isolation**: Child thread panic করলে `main` thread crash করে না (যদি `panic = "unwind"` থাকে)।
//! - **Mutex Poisoning**: কোনো thread `MutexGuard` ধরে রাখা অবস্থায় panic করলে Mutex "poisoned" হয়।
//!   `PoisonError::into_inner()` দিয়ে ডেটা পুনরুদ্ধার (recover) করা যায় যদি invariant ঠিক করা যায়।
//! - **`std::panic::catch_unwind`**: Thread-এর ভেতরেই unwinding panic ধরে ফেলার উপায়।

use std::panic::{self, AssertUnwindSafe};
use std::sync::{Arc, Mutex};
use std::thread;

/// Panic message-কে (`Box<dyn Any + Send>`) মানবপাঠ্য String-এ রূপান্তর করে।
fn extract_panic_message(err: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = err.downcast_ref::<&str>() {
        s.to_string()
    } else if let Some(s) = err.downcast_ref::<String>() {
        s.clone()
    } else {
        String::from("Unknown panic payload")
    }
}

/// একটি কাজ চালায় যা panic করতে পারে, এবং `Result`-এ রূপান্তর করে।
fn run_isolated_task(should_fail: bool) -> Result<&'static str, String> {
    let handle = thread::spawn(move || {
        if should_fail {
            panic!("Simulated unexpected bug in worker!");
        }
        "Task succeeded cleanly"
    });

    handle.join().map_err(extract_panic_message)
}

/// Mutex Poisoning এবং `into_inner()` দিয়ে recovery প্রদর্শন করে।
fn demonstrate_mutex_poison_recovery() -> Vec<i32> {
    let shared_vec = Arc::new(Mutex::new(vec![1, 2, 3]));
    let vec_clone = Arc::clone(&shared_vec);

    let handle = thread::spawn(move || {
        let mut guard = vec_clone.lock().unwrap();
        guard.push(999);
        // Lock ধরে রেখে panic করলে Mutex poisoned হয়ে যায়!
        panic!("Crash while holding MutexGuard!");
    });

    // Worker panic করেছে তা verify করি
    assert!(handle.join().is_err());

    // এখন main thread lock নিলে Err(PoisonError) পাবে, কিন্তু আমরা state reset করে recover করতে পারি
    let mut guard = match shared_vec.lock() {
        Ok(g) => g,
        Err(poisoned) => {
            println!("Detected poisoned Mutex! Recovering and sanitizing state...");
            let mut recovered = poisoned.into_inner();
            // অসম্পূর্ণ বা সন্দেহজনক entry সরিয়ে invariant ঠিক করছি
            recovered.pop();
            recovered
        }
    };
    guard.push(4);
    guard.clone()
}

/// `catch_unwind` ব্যবহার করে একই thread-এর ভেতরে panic আটকানো (যেমন plugin/FFI boundary)।
fn safe_call_with_catch_unwind(val: i32) -> Result<i32, &'static str> {
    let result = panic::catch_unwind(AssertUnwindSafe(|| {
        if val < 0 {
            panic!("Negative value not allowed");
        }
        val * 2
    }));
    result.map_err(|_| "Caught panic inside catch_unwind")
}

fn main() {
    println!("Normal task: {:?}", run_isolated_task(false));
    println!("Failing task: {:?}", run_isolated_task(true));

    let recovered = demonstrate_mutex_poison_recovery();
    println!("Recovered vector after poison: {:?}", recovered);

    println!("catch_unwind(10) = {:?}", safe_call_with_catch_unwind(10));
    println!("catch_unwind(-1) = {:?}", safe_call_with_catch_unwind(-1));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_isolated_task_catches_worker_panic() {
        assert_eq!(run_isolated_task(false), Ok("Task succeeded cleanly"));
        let err = run_isolated_task(true).unwrap_err();
        assert!(err.contains("Simulated unexpected bug"));
    }

    #[test]
    fn test_mutex_poison_recovery() {
        let res = demonstrate_mutex_poison_recovery();
        assert_eq!(res, vec![1, 2, 3, 4]);
    }

    #[test]
    fn test_catch_unwind() {
        assert_eq!(safe_call_with_catch_unwind(5), Ok(10));
        assert!(safe_call_with_catch_unwind(-5).is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `panic = "abort"` vs `panic = "unwind"`: অনেক embedded বা ultra-low-latency binary-তে
//    Cargo.toml-এ `panic = "abort"` সেট করা হয়; তখন thread panic করলে পুরো process সাথে সাথে abort হয়
//    এবং `join()` বা `catch_unwind` দিয়ে তা ধরা যায় না!
// 2. Pitfall: সব জায়গায় blindly `mutex.lock().unwrap()` লিখলে একটি worker thread-এর bug পুরো
//    সার্ভারের সব অন্যান্য worker thread-কেও cascading panic-এ ফেলে দিতে পারে!
// 3. `catch_unwind` general error handling-এর জন্য নয় (সেজন্য `Result` ব্যবহার করুন); এটি কেবল
//    FFI boundaries, test harnesses, এবং thread pool worker supervisors-এ ব্যবহৃত হয়।
