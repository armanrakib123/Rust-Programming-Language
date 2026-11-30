//! # 007: `tokio::spawn` — Concurrent Green Tasks (`tokio::task::JoinHandle`)
//!
//! ## Cargo.toml `[dependencies]`:
//! ```toml
//! [dependencies]
//! tokio = { version = "1", features = ["full"] }
//! ```
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! `foo().await; bar().await;` লিখলে কাজ দুটি **sequentially** চলে! কিন্তু একটি web server-এ
//! প্রতিটি incoming TCP/HTTP request বা background job-কে independent concurrency দিতে হলে
//! **`tokio::spawn`** ব্যবহার করে নতুন **Async Task** (Green thread-এর মতো) তৈরি করতে হয়।
//! একটি `tokio::spawn` মাত্র কয়েকশ byte memory নেয় এবং work-stealing runtime-এর সব core-এ
//! স্বয়ংক্রিয়ভাবে distribute হয়!
//!
//! ## Core Concepts:
//! - **`Send + 'static` Bounds**: Multi-thread runtime task-কে যেকোনো worker thread-এ steal করে
//!   চালাতে পারে, তাই spawned future অবশ্যই `Send + 'static` হতে হবে।
//! - **Fire-and-Forget vs Awaiting `JoinHandle`**: `tokio::spawn` করলে task সাথে সাথে background-এ
//!   schedule হয় (`.await` না করলেও চলে!), এবং `JoinHandle<T>` রিটার্ন করে।
//! - **Task Panic Isolation**: একটি spawned task panic করলে পুরো server crash হয় না; `JoinHandle.await`
//!   `Err(JoinError)` রিটার্ন করে।

use std::time::Duration;
use tokio::task::JoinHandle;

/// একটি independent microservice call-এর simulation।
async fn call_service(service_name: String, delay_ms: u64) -> String {
    tokio::time::sleep(Duration::from_millis(delay_ms)).await;
    format!("Response from {}", service_name)
}

/// একাধিক background task spawn করে তাদের সব ফলাফল সংগ্রহ করে।
async fn fan_out_requests(services: Vec<(&str, u64)>) -> Vec<String> {
    let mut handles: Vec<JoinHandle<String>> = Vec::with_capacity(services.len());

    for (name, delay) in services {
        // `'static` হওয়ার জন্য `&str`-কে owned `String`-এ রূপান্তর করছি
        let owned_name = name.to_string();
        // `tokio::spawn` সাথে সাথেই Tokio scheduler-এ task-টি submit করে দেয়
        let handle = tokio::spawn(async move { call_service(owned_name, delay).await });
        handles.push(handle);
    }

    let mut results = Vec::with_capacity(handles.len());
    for handle in handles {
        // `handle.await` করলে `Result<T, JoinError>` পাওয়া যায় (panic বা cancellation ধরতে)
        match handle.await {
            Ok(resp) => results.push(resp),
            Err(join_err) => eprintln!("Spawned task failed: {}", join_err),
        }
    }
    results
}

#[tokio::main]
async fn main() {
    let services = vec![("auth-svc", 30), ("inventory-svc", 20), ("pricing-svc", 10)];
    let responses = fan_out_requests(services).await;
    println!("All spawned responses: {:?}", responses);

    // Panic isolation demo: একটি task panic করলেও মূল runtime বেঁচে থাকে!
    let faulty_handle = tokio::spawn(async {
        panic!("Unexpected bug in background worker");
    });
    match faulty_handle.await {
        Ok(_) => println!("Unexpectedly succeeded"),
        Err(e) if e.is_panic() => println!("Gracefully caught panic from spawned task!"),
        Err(e) => println!("Task cancelled: {}", e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_fan_out_spawned_tasks() {
        let res = fan_out_requests(vec![("A", 10), ("B", 5)]).await;
        assert_eq!(res, vec!["Response from A", "Response from B"]);
    }

    #[tokio::test]
    async fn test_spawned_task_panic_does_not_crash_caller() {
        let h = tokio::spawn(async {
            panic!("boom");
        });
        let err = h.await.unwrap_err();
        assert!(err.is_panic());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `!Send` Across `.await` Trap: যদি আপনি `tokio::spawn`-এর ভেতর `Rc<T>` বা `std::sync::MutexGuard`
//    ধরে রেখে `.await` করেন, compiler error দেবে: "future cannot be sent between threads safely"।
//    সমাধান: `.await` করার আগেই `MutexGuard` বা `Rc` drop করুন (`{ ... }` block-এ)।
// 2. Unbounded Spawning Danger: Incoming load-এর সাথে সাথে limit ছাড়া `tokio::spawn` করলে
//    memory exhaustion ও scheduler overload হতে পারে; `tokio::sync::Semaphore` দিয়ে concurrency limit করুন।
