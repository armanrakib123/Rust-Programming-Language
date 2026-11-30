//! # 004: Lock-Free Programming Concepts (লক-ফ্রি প্রোগ্রামিং ধারণা)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Ultra-low-latency systems (HFT, game engines, kernel/runtime queues)-এ Mutex context-switch
//!   বা priority inversion এড়াতে Lock-Free data structures ব্যবহৃত হয়।
//!
//! ## Core Concepts:
//! - **Lock-Free**: কোনো thread pause/crash করলেও অন্তত একটি thread progress করবে (CAS loop ভিত্তিক)।
//! - **Wait-Free**: প্রতিটি thread একটি bounded সংখ্যক step-এ কাজ শেষ করবে (যেমন `fetch_add`)।
//! - **ABA Problem**: Value `A -> B -> A` বদলে গেলে CAS ভাবতে পারে কিছুই বদলায়নি!

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

/// Lock-free maximum tracker using Compare-And-Swap (`fetch_max` / CAS loop)।
pub struct LockFreeMax {
    max_val: AtomicUsize,
}

impl LockFreeMax {
    pub fn new(initial: usize) -> Self {
        Self {
            max_val: AtomicUsize::new(initial),
        }
    }

    /// CAS লুপ দিয়ে lock ছাড়াই সর্বোচ্চ মান আপডেট করে।
    pub fn update(&self, candidate: usize) {
        let mut current = self.max_val.load(Ordering::Relaxed);
        while candidate > current {
            match self.max_val.compare_exchange_weak(
                current,
                candidate,
                Ordering::AcqRel,
                Ordering::Relaxed,
            ) {
                Ok(_) => break,
                Err(actual) => current = actual, // অন্য thread মান বদলে দিয়েছে, আবার চেষ্টা করো
            }
        }
    }

    pub fn get(&self) -> usize {
        self.max_val.load(Ordering::Acquire)
    }
}

fn main() {
    let tracker = Arc::new(LockFreeMax::new(0));
    let handles: Vec<_> = [12, 95, 43, 128, 77]
        .into_iter()
        .map(|val| {
            let t = Arc::clone(&tracker);
            thread::spawn(move || t.update(val))
        })
        .collect();

    for h in handles {
        h.join().unwrap();
    }
    println!("Observed Lock-Free Max: {}", tracker.get());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lock_free_max() {
        let tracker = Arc::new(LockFreeMax::new(5));
        let handles: Vec<_> = (1..=50)
            .map(|n| {
                let t = Arc::clone(&tracker);
                thread::spawn(move || t.update(n))
            })
            .collect();
        for h in handles {
            h.join().unwrap();
        }
        assert_eq!(tracker.get(), 50);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `compare_exchange_weak` loop-এ দ্রুত চলে কারণ ARM/RISC-V-এ spurious failure-এর অনুমতি
//    থাকায় extra retry loop দরকার হয় না; single-shot-এ `compare_exchange` ব্যবহার করুন।
// 2. Lock-free সবসময় Mutex-এর চেয়ে দ্রুত নয়! High contention-এ CAS retry spinning CPU পুড়িয়ে দেয়।
