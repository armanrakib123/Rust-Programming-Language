//! # 006: Tokio Runtime Configuration (`#[tokio::main]` ও `tokio::runtime::Builder`)
//!
//! ## Cargo.toml `[dependencies]`:
//! ```toml
//! [dependencies]
//! tokio = { version = "1", features = ["full"] }
//! ```
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! Production সার্ভিসে `#[tokio::main]` শুধু একটি convenience macro; এটি আসলে `tokio::runtime::Runtime`
//! তৈরি করে `block_on(...)` কল করে। কখন **Multi-Threaded Work-Stealing Runtime** আর কখন
//! **Current-Thread Runtime** ব্যবহার করতে হয়, এবং কীভাবে thread-pool size ও blocking pool
//! configure করতে হয় তা System Performance Tuning-এ অত্যন্ত গুরুত্বপূর্ণ।
//!
//! ## Core Concepts:
//! - **Multi-thread Runtime (`new_multi_thread`)**: CPU core অনুযায়ী worker threads তৈরি করে এবং
//!   work-stealing scheduler চালায় (`Send` tasks প্রয়োজন)।
//! - **Current-thread Runtime (`new_current_thread`)**: সব task এক thread-এ চালায় (CLI, tests, বা `!Send` futures-এর জন্য)।
//! - **`spawn_blocking`**: CPU-heavy বা synchronous blocking I/O (যেমন `std::fs`, `bcrypt`) চালানোর আলাদা thread pool!

use std::time::Duration;
use tokio::runtime::Builder;

/// একটি async network/I/O কাজের simulation।
async fn async_io_task(id: usize) -> String {
    // `tokio::time::sleep` OS thread block না করে শুধু task-কে yield করে
    tokio::time::sleep(Duration::from_millis(20)).await;
    format!("Async I/O task {} completed", id)
}

/// CPU-intensive কাজকে কখনোই async worker-এ সরাসরি চালাতে নেই; `spawn_blocking` ব্যবহার করতে হয়।
async fn run_heavy_cpu_safely(n: u64) -> u64 {
    tokio::task::spawn_blocking(move || {
        // এখানে blocking বা heavy computation চললে Tokio-র মূল async worker threads আটকায় না
        (1..=n).sum::<u64>()
    })
    .await
    .expect("Blocking task panicked")
}

/// Custom Multi-threaded Tokio Runtime হাতে তৈরি করে চালানোর উদাহরণ (যা `#[tokio::main]` internally করে)।
fn run_with_custom_builder() -> u64 {
    let runtime = Builder::new_multi_thread()
        // Worker thread সংখ্যা নির্ধারণ (সাধারণত CPU cores-এর সমান)
        .worker_threads(2)
        // Profiling ও debugging-এর জন্য worker threads-এর অর্থপূর্ণ নাম
        .thread_name("faang-api-worker")
        // Thread stack size সেট করা
        .thread_stack_size(2 * 1024 * 1024)
        // `tokio::time`, `tokio::net`, ইত্যাদি I/O ও Timer drivers সক্রিয় করা
        .enable_all()
        .build()
        .expect("Failed to build Tokio runtime");

    // Synchronous জগত থেকে Async জগতে প্রবেশের মূল দরজা হলো `runtime.block_on(...)`
    runtime.block_on(async {
        let msg = async_io_task(1).await;
        println!("{}", msg);
        run_heavy_cpu_safely(10_000).await
    })
}

/// Current-thread (single-threaded) Runtime: `!Send` বা lightweight CLI-এর জন্য আদর্শ।
fn run_current_thread_example() -> String {
    let rt = Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("Failed to build current_thread runtime");

    rt.block_on(async_io_task(99))
}

fn main() {
    let sum = run_with_custom_builder();
    println!("Multi-thread custom runtime result: {}", sum);

    let single = run_current_thread_example();
    println!("Current-thread runtime result: {}", single);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_async_io_and_spawn_blocking() {
        let res = async_io_task(7).await;
        assert_eq!(res, "Async I/O task 7 completed");

        let total = run_heavy_cpu_safely(100).await;
        assert_eq!(total, 5050);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Golden Rule (Alice Ryhl's Rule): "Async code should never spend a long time without reaching an `.await`."
//    যদি কোনো ফাংশন > 10-100 microseconds CPU কাজ করে বা synchronous file/DB কল করে, তবে `spawn_blocking`
//    (অথবা CPU-bound-এর জন্য `rayon`) ব্যবহার করুন!
// 2. Pitfall: একটি `#[tokio::main]`-এর ভেতরে বসে আরেকটি `Runtime::new().block_on()` কল করলে
//    Tokio runtime panic করে ("Cannot start a runtime from within a runtime")!
// 3. `#[tokio::main(flavor = "current_thread")]`: Unit tests ও single-threaded services-এর জন্য দারুণ।
