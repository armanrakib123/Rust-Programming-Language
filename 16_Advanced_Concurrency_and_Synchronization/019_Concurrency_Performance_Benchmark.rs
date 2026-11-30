//! # 019: Concurrency Performance Benchmark (Mutex vs Atomic vs Sharded Lock)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - অনুমান নয়, মাপুন ("Measure, don't guess")!
//! - একই shared counter বা map আপডেটে `Mutex`, `AtomicU64`, এবং **Sharded Lock (Striped Mutex)**-এর
//!   contention ও throughput-এর পার্থক্য বোঝা সিস্টেম অপ্টিমাইজেশনে অপরিহার্য।

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const THREADS: usize = 4;
const ITERS: u64 = 50_000;

fn bench_mutex() -> (u64, Duration) {
    let counter = Arc::new(Mutex::new(0u64));
    let start = Instant::now();
    let handles: Vec<_> = (0..THREADS)
        .map(|_| {
            let c = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..ITERS {
                    *c.lock().unwrap() += 1;
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let val = *counter.lock().unwrap();
    (val, start.elapsed())
}

fn bench_atomic() -> (u64, Duration) {
    let counter = Arc::new(AtomicU64::new(0));
    let start = Instant::now();
    let handles: Vec<_> = (0..THREADS)
        .map(|_| {
            let c = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..ITERS {
                    c.fetch_add(1, Ordering::Relaxed);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    (counter.load(Ordering::Relaxed), start.elapsed())
}

/// Sharded Counter: প্রতিটি thread নিজের shard আপডেট করলে contention শূন্যে নেমে আসে!
fn bench_sharded() -> (u64, Duration) {
    let shards: Arc<Vec<Mutex<u64>>> = Arc::new((0..THREADS).map(|_| Mutex::new(0)).collect());
    let start = Instant::now();
    let handles: Vec<_> = (0..THREADS)
        .map(|tid| {
            let s = Arc::clone(&shards);
            thread::spawn(move || {
                for _ in 0..ITERS {
                    *s[tid].lock().unwrap() += 1;
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let total: u64 = shards.iter().map(|m| *m.lock().unwrap()).sum();
    (total, start.elapsed())
}

fn main() {
    let (m_val, m_time) = bench_mutex();
    let (a_val, a_time) = bench_atomic();
    let (s_val, s_time) = bench_sharded();
    println!("Mutex:   {} in {:?}", m_val, m_time);
    println!("Atomic:  {} in {:?}", a_val, a_time);
    println!("Sharded: {} in {:?}", s_val, s_time);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_strategies_correct_sum() {
        let expected = (THREADS as u64) * ITERS;
        assert_eq!(bench_mutex().0, expected);
        assert_eq!(bench_atomic().0, expected);
        assert_eq!(bench_sharded().0, expected);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Lock Striping / Sharding (`DashMap`-এর মূল কৌশল): একটি বড় `Mutex<HashMap>`-এর বদলে 16 বা 64টি
//    shard-এ ভাগ করলে concurrent throughput বহুগুণ বেড়ে যায়।
// 2. Release mode (`rustc -O` বা `cargo test --release`) ছাড়া benchmark করবেন না!
