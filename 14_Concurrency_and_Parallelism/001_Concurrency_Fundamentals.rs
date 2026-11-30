//! # 001: Concurrency Fundamentals (কনকারেন্সি ফান্ডামেন্টালস)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! Modern multi-core CPU-এর পূর্ণ শক্তি ব্যবহার করতে এবং high-throughput backend systems
//! (যেমন web servers, search engines, distributed databases) তৈরি করতে Concurrency অপরিহার্য।
//! Rust-এর "Fearless Concurrency" মূলত Compile-time Ownership এবং Type System (`Send` ও `Sync`)
//! ব্যবহার করে Data Race সম্পূর্ণভাবে প্রতিরোধ করে।
//!
//! ## Core Concepts:
//! - **Concurrency vs Parallelism**: Concurrency হলো একসাথে একাধিক কাজ manage করা (interleaving),
//!   আর Parallelism হলো একাধিক CPU core-এ একসাথে একাধিক কাজ execute করা।
//! - **Data Race**: দুটি thread একই memory location-এ access করলে, অন্তত একটি write হলে,
//!   এবং কোনো synchronization না থাকলে Data Race ঘটে। Rust compile-time-এ এটি আটকায়।
//! - **Send & Sync Traits**: `Send` মানে ownership অন্য thread-এ transfer করা যায়;
//!   `Sync` মানে `&T` একাধিক thread থেকে safely share করা যায়।
//!
//! ## Time & Space Complexity:
//! - Thread spawn overhead: ~10-50 µs এবং প্রতিটি OS thread-এর default stack ~2 MB (Linux-এ)।

use std::thread;
use std::time::{Duration, Instant};

/// একটি CPU-bound বা I/O-bound কাজের simulation করে।
/// `task_id` ও `duration_ms` নিয়ে কাজটি সম্পন্ন করে ফলাফল রিটার্ন করে।
fn simulate_work(task_id: u32, duration_ms: u64) -> String {
    // thread::sleep বর্তমান thread-কে নির্দিষ্ট সময়ের জন্য block করে (OS scheduler অন্য thread চালায়)
    thread::sleep(Duration::from_millis(duration_ms));
    format!("Task #{} completed in {}ms", task_id, duration_ms)
}

/// Sequential execution: একটি কাজ শেষ হওয়ার পর আরেকটি শুরু হয়।
fn run_sequential(tasks: &[(u32, u64)]) -> Vec<String> {
    let mut results = Vec::with_capacity(tasks.len());
    for &(id, ms) in tasks {
        results.push(simulate_work(id, ms));
    }
    results
}

/// Concurrent/Parallel execution: প্রতিটি কাজের জন্য আলাদা OS thread তৈরি করা হয়।
fn run_concurrent(tasks: &[(u32, u64)]) -> Vec<String> {
    let mut handles = Vec::with_capacity(tasks.len());

    for &(id, ms) in tasks {
        // `move` keyword ছাড়াই `u32` এবং `u64` Copy trait implement করে বলে closure-এ কপি হয়ে যায়,
        // তবুও স্পষ্টভাবে `move` ব্যবহার করা Rust-এ ভালো অভ্যাস।
        let handle = thread::spawn(move || simulate_work(id, ms));
        handles.push(handle);
    }

    // সব thread-এর ফলাফল সংগ্রহ করার জন্য `join()` কল করা হচ্ছে
    handles
        .into_iter()
        .map(|h| h.join().expect("Worker thread panicked"))
        .collect()
}

/// Compile-time thread safety যাচাই করার helper function (`Send + Sync` bound)।
fn assert_send_sync<T: Send + Sync>() {}

fn main() {
    // মৌলিক primitive এবং String type যে Send + Sync, তা compile-time-এ প্রমাণ করি
    assert_send_sync::<i32>();
    assert_send_sync::<String>();

    let tasks = vec![(1, 40), (2, 40), (3, 40)];

    // ১. Sequential Execution পরিমাপ
    let seq_start = Instant::now();
    let seq_res = run_sequential(&tasks);
    let seq_elapsed = seq_start.elapsed();
    println!("Sequential ({:?}): {:?}", seq_elapsed, seq_res);

    // ২. Concurrent Execution পরিমাপ
    let conc_start = Instant::now();
    let conc_res = run_concurrent(&tasks);
    let conc_elapsed = conc_start.elapsed();
    println!("Concurrent ({:?}): {:?}", conc_elapsed, conc_res);

    // লক্ষ্য করুন: Concurrent execution প্রায় max(durations) সময়েই শেষ হয়!
    println!(
        "Speedup achieved: {:.2}x",
        seq_elapsed.as_secs_f64() / conc_elapsed.as_secs_f64().max(0.0001)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sequential_and_concurrent_results_match() {
        let tasks = vec![(10, 10), (20, 15), (30, 5)];
        let seq = run_sequential(&tasks);
        let conc = run_concurrent(&tasks);
        assert_eq!(seq.len(), 3);
        assert_eq!(seq, conc);
    }

    #[test]
    fn test_empty_tasks() {
        let tasks: Vec<(u32, u64)> = vec![];
        assert!(run_concurrent(&tasks).is_empty());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Interview Tip: "Rust কীভাবে Data Race আটকায়?" — উত্তর: Ownership, Borrowing rules
//    (একটি mutable reference অথবা একাধিক immutable references), এবং Send/Sync marker traits-এর মাধ্যমে।
// 2. Race Condition vs Data Race: Rust Data Race (memory unsafety) আটকায়, কিন্তু Logical Race Condition
//    (যেমন দুটি thread-এর execution order-এর ওপর নির্ভরশীল bug) আটকাতে পারে না।
// 3. Pitfall: ছোট কাজের জন্য অতিরিক্ত OS thread তৈরি করলে context switching ও stack memory overhead
//    বেড়ে performance কমে যেতে পারে; সেক্ষেত্রে Thread Pool বা Async I/O ব্যবহার করা উচিত।
