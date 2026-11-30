//! # 012: Semaphores (সেমাফোর — Concurrency Limiting)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - DB connection pool, HTTP client rate limit, বা max concurrent worker limit (যেমন সর্বোচ্চ
//!   ১০টি parallel request) নিয়ন্ত্রণে Semaphore অপরিহার্য।
//! - Rust `std`-এ সরাসরি `Semaphore` নেই (Tokio-তে `tokio::sync::Semaphore` আছে), তাই
//!   `Mutex<usize> + Condvar` দিয়ে counting semaphore তৈরি করা ইন্টারভিউয়ের জনপ্রিয় প্রশ্ন!

use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

/// `Mutex + Condvar` দিয়ে তৈরি Counting Semaphore।
pub struct CountingSemaphore {
    permits: Mutex<usize>,
    cvar: Condvar,
}

impl CountingSemaphore {
    pub fn new(max_permits: usize) -> Self {
        Self {
            permits: Mutex::new(max_permits),
            cvar: Condvar::new(),
        }
    }

    pub fn acquire(&self) {
        let mut count = self.permits.lock().unwrap();
        while *count == 0 {
            count = self.cvar.wait(count).unwrap();
        }
        *count -= 1;
    }

    pub fn release(&self) {
        let mut count = self.permits.lock().unwrap();
        *count += 1;
        self.cvar.notify_one();
    }

    /// RAII Permit Guard যাতে panic হলেও permit স্বয়ংক্রিয়ভাবে ফেরত যায়।
    pub fn acquire_guard(&self) -> SemaphoreGuard<'_> {
        self.acquire();
        SemaphoreGuard { sem: self }
    }
}

pub struct SemaphoreGuard<'a> {
    sem: &'a CountingSemaphore,
}

impl Drop for SemaphoreGuard<'_> {
    fn drop(&mut self) {
        self.sem.release();
    }
}

fn main() {
    let sem = Arc::new(CountingSemaphore::new(2)); // সর্বোচ্চ 2টি thread একসাথে চলবে
    let active = Arc::new(std::sync::atomic::AtomicUsize::new(0));

    let handles: Vec<_> = (0..5)
        .map(|id| {
            let s = Arc::clone(&sem);
            let act = Arc::clone(&active);
            thread::spawn(move || {
                let _permit = s.acquire_guard();
                let cur = act.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
                println!("Worker {} acquired permit (active = {})", id, cur);
                assert!(cur <= 2);
                thread::sleep(Duration::from_millis(10));
                act.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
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
    fn test_semaphore_caps_concurrency() {
        let sem = Arc::new(CountingSemaphore::new(3));
        let active = Arc::new(AtomicUsize::new(0));
        let max_seen = Arc::new(AtomicUsize::new(0));

        let handles: Vec<_> = (0..12)
            .map(|_| {
                let (s, a, m) = (Arc::clone(&sem), Arc::clone(&active), Arc::clone(&max_seen));
                thread::spawn(move || {
                    let _g = s.acquire_guard();
                    let cur = a.fetch_add(1, Ordering::SeqCst) + 1;
                    m.fetch_max(cur, Ordering::SeqCst);
                    thread::sleep(Duration::from_millis(5));
                    a.fetch_sub(1, Ordering::SeqCst);
                })
            })
            .collect();

        for h in handles {
            h.join().unwrap();
        }
        assert!(max_seen.load(Ordering::SeqCst) <= 3);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Semaphore vs Mutex: Mutex-এর ownership থাকে (যে thread lock নেয় সে-ই ছাড়ে);
//    Semaphore হলো signaling/permit mechanism (এক thread acquire করে অন্য thread release করতে পারে)।
// 2. সর্বদা RAII Guard (`SemaphoreGuard`) রিটার্ন করুন যাতে early return বা panic-এ permit leak না হয়।
