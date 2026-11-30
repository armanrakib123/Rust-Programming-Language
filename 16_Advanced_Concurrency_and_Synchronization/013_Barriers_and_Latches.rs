//! # 013: Barriers and Latches (`std::sync::Barrier` ও CountDownLatch)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Parallel simulation, map-reduce phases, বা multi-threaded test setup-এ সব worker thread
//!   একই সাথে শুরু বা একটি phase শেষ না করা পর্যন্ত পরের ধাপে যাওয়া থামাতে Barrier/Latch লাগে।
//!
//! ## Core Concepts:
//! - **`std::sync::Barrier`**: $N$টি thread `wait()` কল না করা পর্যন্ত সবাই থামে; ঠিক $N$-তম
//!   thread পৌঁছলে সবাই ছাড়া পায় (এবং ঠিক একজন `is_leader() == true` পায়)।
//! - **Latch (Single-use)**: Countdown শূন্য না হওয়া পর্যন্ত waiter-রা অপেক্ষা করে।

use std::sync::{Arc, Barrier, Condvar, Mutex};
use std::thread;

/// Reusable CountDownLatch implementation (Java/C++ latch-এর Rust সংস্করণ)।
pub struct CountDownLatch {
    remaining: Mutex<usize>,
    cvar: Condvar,
}

impl CountDownLatch {
    pub fn new(count: usize) -> Self {
        Self {
            remaining: Mutex::new(count),
            cvar: Condvar::new(),
        }
    }

    pub fn count_down(&self) {
        let mut r = self.remaining.lock().unwrap();
        if *r > 0 {
            *r -= 1;
            if *r == 0 {
                self.cvar.notify_all();
            }
        }
    }

    pub fn wait(&self) {
        let mut r = self.remaining.lock().unwrap();
        while *r > 0 {
            r = self.cvar.wait(r).unwrap();
        }
    }
}

fn main() {
    let n = 4;
    let barrier = Arc::new(Barrier::new(n));
    let handles: Vec<_> = (0..n)
        .map(|id| {
            let b = Arc::clone(&barrier);
            thread::spawn(move || {
                println!("Thread {} finished Phase 1", id);
                let res = b.wait();
                if res.is_leader() {
                    println!("--- Barrier Leader {} coordinated Phase 2 start ---", id);
                }
                println!("Thread {} executing Phase 2", id);
            })
        })
        .collect();

    for h in handles {
        h.join().unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn test_countdown_latch() {
        let latch = Arc::new(CountDownLatch::new(3));
        let completed = Arc::new(AtomicUsize::new(0));

        for _ in 0..3 {
            let l = Arc::clone(&latch);
            let c = Arc::clone(&completed);
            thread::spawn(move || {
                c.fetch_add(1, Ordering::SeqCst);
                l.count_down();
            });
        }
        latch.wait();
        assert_eq!(completed.load(Ordering::SeqCst), 3);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `Barrier` cyclic (reusable): একবার সব thread ছাড়া পেলে পরবর্তী `wait()`-এ আবার নতুন করে কাজ করে।
//    `CountDownLatch` one-shot: শূন্য হয়ে গেলে আর রিসেট হয় না।
// 2. Deadlock warning: যদি `Barrier::new(4)` দিয়ে মাত্র 3টি thread `wait()` করে, তবে প্রোগ্রাম অনন্তকাল আটকে থাকবে!
