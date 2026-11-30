//! # 012: Atomic Types (`std::sync::atomic`)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! High-QPS (Queries Per Second) সিস্টেমে প্রতি request-এ `Mutex` lock/unlock করলে
//! OS kernel contention, cache-line bouncing, এবং context-switch overhead হয়।
//! `AtomicUsize`, `AtomicU64`, `AtomicBool` সরাসরি CPU-এর hardware atomic instructions
//! (যেমন x86-এ `LOCK XADD`, `CMPXCHG`) ব্যবহার করে **Lock-free** ও অত্যন্ত দ্রুত synchronization দেয়।
//!
//! ## Core Concepts:
//! - **Lock-Free Programming**: কোনো thread block বা sleep করে না; অন্তত একটি thread সবসময় progress করে।
//! - **Common Methods**: `load`, `store`, `fetch_add`, `fetch_sub`, `swap`, `compare_exchange` (CAS)।
//! - **Compare-And-Swap (CAS) Loop**: Atomic-ভাবে complex state transition (যেমন max update বা
//!   lock-free stack push) করার মূল ভিত্তি।

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

/// Lock-free atomic counter ও shutdown flag সমৃদ্ধ service state।
struct ServiceMetrics {
    requests_total: AtomicU64,
    max_latency_ms: AtomicU64,
    shutdown_requested: AtomicBool,
}

impl ServiceMetrics {
    fn new() -> Self {
        Self {
            requests_total: AtomicU64::new(0),
            max_latency_ms: AtomicU64::new(0),
            shutdown_requested: AtomicBool::new(false),
        }
    }

    /// Lock ছাড়াই atomic increment (অত্যন্ত দ্রুত, wait-free)।
    fn inc_requests(&self) -> u64 {
        // `fetch_add` আগের মান রিটার্ন করে, তাই নতুন মান পেতে + 1 করছি
        self.requests_total.fetch_add(1, Ordering::Relaxed) + 1
    }

    /// Compare-And-Swap (CAS) লুপ ব্যবহার করে Lock-free ভাবে maximum latency আপডেট করে।
    fn record_latency_max(&self, latency_ms: u64) {
        let mut current = self.max_latency_ms.load(Ordering::Relaxed);
        while latency_ms > current {
            // `compare_exchange_weak` loop-এর ভেতরে ব্যবহার করা ভালো (ARM-এ দ্রুততর)
            match self.max_latency_ms.compare_exchange_weak(
                current,
                latency_ms,
                Ordering::AcqRel,
                Ordering::Relaxed,
            ) {
                Ok(_) => break, // সফলভাবে আপডেট হয়েছে!
                Err(actual) => current = actual, // অন্য thread মান বদলে দিয়েছে, তাই retry
            }
        }
    }

    fn request_shutdown(&self) {
        self.shutdown_requested.store(true, Ordering::Release);
    }

    fn is_shutting_down(&self) -> bool {
        self.shutdown_requested.load(Ordering::Acquire)
    }
}

/// Unique Request ID generator (Snowflake/Distributed ID-এর স্থানীয় সংস্করণ)।
fn next_id(seq: &AtomicUsize) -> usize {
    seq.fetch_add(1, Ordering::Relaxed)
}

fn main() {
    let metrics = Arc::new(ServiceMetrics::new());
    let id_gen = Arc::new(AtomicUsize::new(1000));
    let mut handles = Vec::new();

    for t in 0..4 {
        let m = Arc::clone(&metrics);
        let gen = Arc::clone(&id_gen);
        handles.push(thread::spawn(move || {
            for i in 0..100 {
                let _req_id = next_id(&gen);
                m.inc_requests();
                let simulated_latency = ((t * 17 + i) % 95) as u64;
                m.record_latency_max(simulated_latency);
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    metrics.request_shutdown();
    println!(
        "Total Requests: {}, Max Latency: {}ms, Shutting down: {}",
        metrics.requests_total.load(Ordering::Acquire),
        metrics.max_latency_ms.load(Ordering::Acquire),
        metrics.is_shutting_down()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_atomic_counter_and_cas_max() {
        let metrics = Arc::new(ServiceMetrics::new());
        let mut handles = Vec::new();
        for t in 1..=5 {
            let m = Arc::clone(&metrics);
            handles.push(thread::spawn(move || {
                for _ in 0..100 {
                    m.inc_requests();
                }
                m.record_latency_max(t * 25);
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
        assert_eq!(metrics.requests_total.load(Ordering::SeqCst), 500);
        assert_eq!(metrics.max_latency_ms.load(Ordering::SeqCst), 125);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. False Sharing (Cache-line bouncing!): যদি দুটি আলাদা `AtomicU64` পাশাপাশি memory-তে থাকে
//    (একই 64-byte CPU cache line-এ) এবং দুইটি core সেগুলোতে ক্রমাগত write করে, তবে hardware
//    cache coherency protocol-এর কারণে performance ১০x কমে যায়! সমাধান: `#[repr(align(64))]` padding।
// 2. `compare_exchange` vs `compare_exchange_weak`: `weak` variant-এ spurious failure হতে পারে
//    (LL/SC architectures যেমন ARM64/Apple Silicon-এ), তাই এটি শুধু loop-এ ব্যবহার করুন; single check-এ নয়।
// 3. Atomic শুধু primitive word-size types-এর জন্য; struct-এর জন্য `Mutex` বা `ArcSwap` লাগে।
