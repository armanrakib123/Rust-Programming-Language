//! # 015: Parallel Iterators with Rayon (রেয়ন দিয়ে প্যারালাল ইটারেশন)
//!
//! ## Cargo.toml Dependency:
//! ```toml
//! [dependencies]
//! rayon = "1.10"
//! ```
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - CPU-bound ডেটা প্রসেসিং (image processing, log parsing, matrix math, parallel sort)-এ
//!   `.iter()`-কে শুধু `.par_iter()` করলেই work-stealing thread pool-এ অটো parallel হয়ে যায়!
//!
//! ## Core Concepts:
//! - Rayon **Work-Stealing** অ্যালগরিদম ব্যবহার করে এবং `Send`/`Sync` দিয়ে compile-time data-race safety নিশ্চিত করে।
//! - নিচের কোডে `rayon`-এর আসল API-এর পাশাপাশি `std::thread::scope` দিয়ে একটি zero-dependency
//!   parallel map-reduce দেখানো হয়েছে যাতে আপনি আজই `rustc` দিয়ে চালাতে পারেন!

/*
// === Real Rayon Usage (Cargo প্রজেক্টে `rayon = "1.10"` যোগ করে চালান) ===
use rayon::prelude::*;

pub fn rayon_sum_of_squares(nums: &[i64]) -> i64 {
    nums.par_iter().map(|&x| x * x).sum()
}

pub fn rayon_parallel_sort(data: &mut [i32]) {
    data.par_sort_unstable();
}
*/

use std::thread;

/// `std::thread::scope` দিয়ে Rayon-স্টাইলের zero-copy parallel chunk map-reduce।
pub fn parallel_sum_of_squares(nums: &[i64], num_threads: usize) -> i64 {
    if nums.is_empty() {
        return 0;
    }
    let chunk_size = (nums.len() + num_threads - 1) / num_threads.max(1);
    thread::scope(|s| {
        let handles: Vec<_> = nums
            .chunks(chunk_size)
            .map(|chunk| s.spawn(move || chunk.iter().map(|&x| x * x).sum::<i64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

fn main() {
    let data: Vec<i64> = (1..=100).collect();
    let total = parallel_sum_of_squares(&data, 4);
    println!("Parallel sum of squares (1..=100): {}", total);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parallel_sum_of_squares() {
        let data: Vec<i64> = (1..=10).collect();
        assert_eq!(parallel_sum_of_squares(&data, 3), 385);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Rayon vs Tokio: CPU-bound ভারী হিসাবের জন্য `Rayon`, আর I/O-bound (network/DB) কাজের জন্য
//    `Tokio`! কখনো Tokio worker thread-এ ভারী CPU কাজ চালাবেন না; `rayon` বা `spawn_blocking` ব্যবহার করুন।
// 2. ছোট array-তে (`len < ~1000`) parallel overhead sequential-এর চেয়ে ধীর হতে পারে।
