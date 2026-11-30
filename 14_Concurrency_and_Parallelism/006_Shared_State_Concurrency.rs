//! # 006: Shared State Concurrency (শেয়ার্ড স্টেট কনকারেন্সি)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! Distributed caches, in-memory metrics counters, connection pools, এবং rate limiters-এর মতো
//! সিস্টেমে একাধিক thread-কে একই shared state read ও update করতে হয়।
//! Go-তে প্রবাদ আছে "Share memory by communicating", তবে high-performance shared cache বা
//! low-latency counter-এ Shared-State Concurrency অপরিহার্য। Rust-এ `Arc<Mutex<T>>` হলো
//! shared mutable state-এর canonical safe pattern।
//!
//! ## Core Concepts:
//! - **Interior Mutability**: `&T` (immutable reference) থাকা সত্ত্বেও ভেতরের ডেটা safely পরিবর্তন করা।
//! - **Single-threaded (`Rc<RefCell<T>>`) vs Multi-threaded (`Arc<Mutex<T>>`)**:
//!   `Rc` এবং `RefCell` thread-safe নয় (`!Send`, `!Sync`), তাই multi-thread-এ compile হয় না!
//! - **Critical Section**: যে কোড অংশে lock ধরে shared data modify করা হয়। এটি যতটা সম্ভব ছোট রাখা উচিত।

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

/// Production-style thread-safe request counter & latency tracker।
struct MetricsRegistry {
    // Arc: একাধিক thread-কে shared ownership দেয়
    // Mutex: একবারে কেবল একটি thread-কে ভেতরের HashMap modify করতে দেয়
    counts: Arc<Mutex<HashMap<String, u64>>>,
}

impl MetricsRegistry {
    fn new() -> Self {
        Self {
            counts: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// নতুন worker thread-এ দেওয়ার জন্য হালকা clone (শুধু atomic reference count বাড়ে)
    fn clone_handle(&self) -> Self {
        Self {
            counts: Arc::clone(&self.counts),
        }
    }

    /// নির্দিষ্ট endpoint-এর request count 1 বাড়ায়
    fn record_hit(&self, endpoint: &str) {
        // Lock নেওয়া হচ্ছে; `.unwrap()` poison হলে panic করবে
        let mut map = self.counts.lock().expect("Metrics mutex poisoned");
        *map.entry(endpoint.to_string()).or_insert(0) += 1;
        // `map` (MutexGuard) এখানেই scope শেষে drop হবে এবং lock auto-release হবে (RAII)
    }

    /// বর্তমান metrics-এর একটি snapshot কপি রিটার্ন করে
    fn snapshot(&self) -> HashMap<String, u64> {
        let map = self.counts.lock().expect("Metrics mutex poisoned");
        map.clone()
    }
}

fn simulate_traffic(workers: usize, hits_per_worker: usize) -> HashMap<String, u64> {
    let registry = MetricsRegistry::new();
    let mut handles = Vec::with_capacity(workers);

    for _ in 0..workers {
        let reg = registry.clone_handle();
        handles.push(thread::spawn(move || {
            for i in 0..hits_per_worker {
                let endpoint = if i % 2 == 0 { "/api/search" } else { "/api/checkout" };
                reg.record_hit(endpoint);
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    registry.snapshot()
}

fn main() {
    let stats = simulate_traffic(4, 500);
    println!("Final Shared Metrics Snapshot: {:?}", stats);
    let total: u64 = stats.values().sum();
    println!("Total requests recorded accurately: {}", total);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shared_metrics_accuracy_no_lost_updates() {
        let stats = simulate_traffic(8, 250);
        assert_eq!(stats.get("/api/search"), Some(&1000));
        assert_eq!(stats.get("/api/checkout"), Some(&1000));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Lost Update Problem: Synchronization ছাড়া `count += 1` করলে read-modify-write race-এ অনেক
//    update হারিয়ে যায়। Rust compile-time-এই `Arc<T>`-কে immutable রেখে `Mutex` ছাড়া mutate করতে দেয় না!
// 2. Lock Contention: যদি সব thread একটিই `Mutex<HashMap>`-এ ঘন ঘন write করে, তবে performance কমে যায়।
//    FAANG scale-এ সমাধান: Sharded Locks (যেমন `DashMap` বা Nটি bucket-এ আলাদা Mutex) অথবা thread-local aggregation।
// 3. Pitfall: Lock ধরে রেখে কখনো blocking I/O বা `thread::sleep` করবেন না!
