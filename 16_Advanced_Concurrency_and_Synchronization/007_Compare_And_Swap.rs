//! # 007: Compare-And-Swap (CAS) Operations
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - প্রায় প্রতিটি lock-free algorithm, optimistic concurrency control, এবং atomic state machine-এর
//!   হৃৎপিণ্ড হলো Compare-And-Swap (`compare_exchange`)।
//!
//! ## Core Concepts:
//! - `compare_exchange(current, new, success_ord, failure_ord)`:
//!   যদি মেমোরিতে থাকা মান == `current` হয়, তবে atomically `new` বসিয়ে `Ok(current)` দেয়;
//!   নাহলে কিছুই না বদলে `Err(actual_value)` ফেরত দেয়।

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;
use std::thread;

const STATE_IDLE: u8 = 0;
const STATE_RUNNING: u8 = 1;
const STATE_DONE: u8 = 2;

/// CAS-ভিত্তিক Lock-Free State Machine।
pub struct TaskState {
    state: AtomicU8,
}

impl TaskState {
    pub fn new() -> Self {
        Self {
            state: AtomicU8::new(STATE_IDLE),
        }
    }

    /// কেবল IDLE থাকলেই RUNNING-এ নেবে (ঠিক একজনই জিতবে)।
    pub fn try_start(&self) -> bool {
        self.state
            .compare_exchange(STATE_IDLE, STATE_RUNNING, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    }

    pub fn finish(&self) -> Result<u8, u8> {
        self.state.compare_exchange(
            STATE_RUNNING,
            STATE_DONE,
            Ordering::AcqRel,
            Ordering::Acquire,
        )
    }

    pub fn current(&self) -> u8 {
        self.state.load(Ordering::Acquire)
    }
}

fn main() {
    let task = Arc::new(TaskState::new());
    let handles: Vec<_> = (0..4)
        .map(|id| {
            let t = Arc::clone(&task);
            thread::spawn(move || {
                if t.try_start() {
                    println!("Thread {} won the CAS race and started task!", id);
                    let _ = t.finish();
                } else {
                    println!("Thread {} lost CAS race.", id);
                }
            })
        })
        .collect();

    for h in handles {
        h.join().unwrap();
    }
    println!("Final state: {}", task.current());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cas_state_transition() {
        let ts = TaskState::new();
        assert!(ts.try_start());
        assert!(!ts.try_start()); // দ্বিতীয়বার fail হবে
        assert_eq!(ts.finish(), Ok(STATE_RUNNING));
        assert_eq!(ts.current(), STATE_DONE);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `fetch_update` মেথড Rust stdlib-এ CAS লুপের একটি নিরাপদ ও সংক্ষিপ্ত ergonomic wrapper।
// 2. Distributed DB (DynamoDB, Spanner, Etcd)-এর Optimistic Locking / Conditional Put আসলে
//    distributed CAS-এরই রূপ।
