//! # 005: Atomic Boolean (অ্যাটমিক বুলিয়ান)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Graceful shutdown flags, health-check readiness toggles, one-time initialization,
//!   এবং simple spinlock তৈরিতে `AtomicBool` ব্যবহৃত হয়।
//!
//! ## Core Concepts:
//! - `AtomicBool` একটি lock-free 1-byte boolean যা একাধিক thread নিরাপদে read/write করতে পারে।
//! - `swap` এবং `compare_exchange` দিয়ে atomic flag claim করা যায়।

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

/// Graceful Shutdown Signal Pattern — worker threads flag দেখে থামে।
pub struct ShutdownSignal {
    stopped: AtomicBool,
}

impl ShutdownSignal {
    pub fn new() -> Self {
        Self {
            stopped: AtomicBool::new(false),
        }
    }

    pub fn trigger(&self) {
        self.stopped.store(true, Ordering::Release);
    }

    pub fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::Acquire)
    }

    /// ঠিক একটিই thread একবার cleanup চালাতে চাইলে `swap` বা `compare_exchange` ব্যবহার করুন।
    pub fn claim_once(&self) -> bool {
        self.stopped
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    }
}

fn main() {
    let signal = Arc::new(ShutdownSignal::new());
    let s_worker = Arc::clone(&signal);

    let worker = thread::spawn(move || {
        let mut ticks = 0;
        while !s_worker.is_stopped() {
            ticks += 1;
            thread::sleep(Duration::from_millis(5));
        }
        ticks
    });

    thread::sleep(Duration::from_millis(20));
    signal.trigger();
    let ticks = worker.join().unwrap();
    println!("Worker stopped cleanly after {} ticks.", ticks);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_claim_once_exactly_one_winner() {
        let flag = Arc::new(ShutdownSignal::new());
        let winners: usize = (0..8)
            .map(|_| {
                let f = Arc::clone(&flag);
                thread::spawn(move || usize::from(f.claim_once()))
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|h| h.join().unwrap())
            .sum();
        assert_eq!(winners, 1);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Flag check-এর জন্য `Ordering::Relaxed` অনেক সময় যথেষ্ট শুধু একটি boolean হলে, কিন্তু
//    flag true হওয়ার আগে লেখা অন্য কোনো shared data দেখতে চাইলে অবশ্যই `Release`/`Acquire` দিন।
