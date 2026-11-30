//! # 006: Atomic Counters (অ্যাটমিক কাউন্টারস)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Telemetry metrics, request IDs, rate-limiting counters, এবং reference counting-এ
//!   `Mutex<u64>`-এর বদলে `AtomicU64`/`AtomicUsize` ব্যবহার করলে contention কমে।
//!
//! ## Core Concepts:
//! - `fetch_add(1, Ordering::Relaxed)` আগের মান return করে এবং 1 যোগ করে।
//! - High-throughput সিস্টেমে একই cache line-এ একাধিক counter থাকলে **False Sharing** হয়!

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;

/// Cache-line padding (`#[repr(align(64))]`) দিয়ে False Sharing প্রতিরোধের উদাহরণ।
#[repr(align(64))]
pub struct PaddedCounter {
    pub count: AtomicU64,
}

impl PaddedCounter {
    pub fn new() -> Self {
        Self {
            count: AtomicU64::new(0),
        }
    }

    pub fn inc(&self) -> u64 {
        self.count.fetch_add(1, Ordering::Relaxed)
    }

    pub fn get(&self) -> u64 {
        self.count.load(Ordering::Relaxed)
    }
}

fn main() {
    let global_id = Arc::new(PaddedCounter::new());
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let c = Arc::clone(&global_id);
            thread::spawn(move || {
                for _ in 0..1000 {
                    c.inc();
                }
            })
        })
        .collect();

    for h in handles {
        h.join().unwrap();
    }
    println!("Total generated IDs: {}", global_id.get());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_atomic_counter_exact_sum() {
        let counter = Arc::new(PaddedCounter::new());
        let threads: Vec<_> = (0..8)
            .map(|_| {
                let c = Arc::clone(&counter);
                thread::spawn(move || {
                    for _ in 0..500 {
                        c.inc();
                    }
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        assert_eq!(counter.get(), 4000);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. False Sharing: আধুনিক CPU-তে একটি cache line সাধারণত 64 bytes। দুটি আলাদা thread যদি
//    পাশাপাশি থাকা দুটি `AtomicU64` (8+8 bytes) আপডেট করে, তবে পুরো cache line বারবার invalidate হয়!
//    `#[repr(align(64))]` (বা `crossbeam_utils::CachePadded`) এই bottleneck দূর করে।
