//! # 002: Thread Safety Properties (থ্রেড সেফটি প্রপার্টিজ)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - কোনো একটি shared data structure কেন thread-safe তা প্রমাণ করতে হলে **Invariants**,
//!   **Atomicity**, ও **Interior Mutability**-র মধ্যে পার্থক্য বুঝতে হয়।
//!
//! ## Core Concepts:
//! - Immutable shared state (`&T` যেখানে interior mutability নেই) সবসময় thread-safe।
//! - Shared mutable state-এর জন্য অবশ্যই synchronization (`Mutex`, `RwLock`, `Atomic*`) লাগে।

use std::sync::{Arc, RwLock};
use std::thread;

/// Thread-safe Counter যা encapsulation-এর মাধ্যমে সব invariant রক্ষা করে।
pub struct SafeMetrics {
    requests: RwLock<u64>,
    errors: RwLock<u64>,
}

impl SafeMetrics {
    pub fn new() -> Self {
        Self {
            requests: RwLock::new(0),
            errors: RwLock::new(0),
        }
    }

    pub fn record_request(&self, failed: bool) {
        *self.requests.write().unwrap() += 1;
        if failed {
            *self.errors.write().unwrap() += 1;
        }
    }

    pub fn snapshot(&self) -> (u64, u64) {
        let req = *self.requests.read().unwrap();
        let err = *self.errors.read().unwrap();
        (req, err)
    }
}

fn main() {
    let metrics = Arc::new(SafeMetrics::new());
    let mut handles = Vec::new();

    for i in 0..4 {
        let m = Arc::clone(&metrics);
        handles.push(thread::spawn(move || {
            for j in 0..50 {
                m.record_request((i + j) % 10 == 0);
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    println!("Total (requests, errors): {:?}", metrics.snapshot());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_thread_safe_metrics() {
        let m = Arc::new(SafeMetrics::new());
        let threads: Vec<_> = (0..4)
            .map(|_| {
                let mc = Arc::clone(&m);
                thread::spawn(move || {
                    for _ in 0..100 {
                        mc.record_request(true);
                    }
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        assert_eq!(m.snapshot(), (400, 400));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. "Thread-safe class" মানে caller যেন দুর্ঘটনাবশত lock ছাড়া ভেতরের ফিল্ড বদলাতে না পারে;
//    তাই fields private রেখে safe public methods expose করাই সেরা চর্চা।
// 2. Lock poisoning: Rust-এ কোনো thread panic করলে `Mutex`/`RwLock` poisoned হয় যাতে
//    অন্যান্য thread corrupt invariant দেখতে না পায়।
