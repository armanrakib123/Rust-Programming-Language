//! # Concurrency Testing in Rust
//! 
//! এই মডিউলে মাল্টিথ্রেডিং, ডেটাসেস রেস কন্ডিশন এবং এটমিক অপারেশন টেস্ট করার পদ্ধতি দেখানো হয়েছে।
//!
//! ## Core Concepts:
//! 1. **`std::thread::spawn`**: মাল্টিপল থ্রেড স্পিন করে শেয়ার্ড স্টেট বা কাউন্টার টেস্ট করা।
//! 2. **`Arc<Mutex<T>>`**: থ্রেড সেফ কাউন্টার বা ডাটা স্ট্রাকচার ভ্যালিডেশন।

use std::sync::{Arc, Mutex};
use std::thread;

pub struct ThreadSafeCounter {
    value: Arc<Mutex<u64>>,
}

impl ThreadSafeCounter {
    pub fn new() -> Self {
        Self {
            value: Arc::new(Mutex::new(0)),
        }
    }

    pub fn increment(&self) {
        let mut val = self.value.lock().unwrap();
        *val += 1;
    }

    pub fn get(&self) -> u64 {
        *self.value.lock().unwrap()
    }
}

fn main() {
    println!("=== Concurrency Testing Demo ===");
    let counter = ThreadSafeCounter::new();
    counter.increment();
    println!("Counter value: {}", counter.get());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_concurrent_counter_increments() {
        let counter = ThreadSafeCounter::new();
        let mut handles = vec![];

        // ১০টি থ্রেড তৈরি করে প্রত্যেকে ১০০ বার কাউন্টার বাড়াবে
        for _ in 0..10 {
            let c_clone = Arc::clone(&counter.value);
            let handle = thread::spawn(move || {
                for _ in 0..100 {
                    let mut val = c_clone.lock().unwrap();
                    *val += 1;
                }
            });
            handles.push(handle);
        }

        // সব থ্রেড শেষ হওয়ার জন্য অপেক্ষা করা
        for handle in handles {
            handle.join().unwrap();
        }

        assert_eq!(counter.get(), 1000);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. **Data Races vs Race Conditions**: Rust কম্পাইলার ডেটা রেস (Data Race) সম্পূর্ণ নিষিদ্ধ করে, কিন্তু লজিক্যাল রেস কন্ডিশন (Race Conditions) টেস্টের মাধ্যমেই ধরতে হয়।
// 2. **Join Handles**: থ্রেড স্পিন করার পর `join()` কল না করলে থ্রেড প্যানিক হ্যান্ডলিং মিস হতে পারে।
