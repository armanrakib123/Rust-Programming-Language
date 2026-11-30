//! # 010: Condition Variables (`std::sync::Condvar`)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Busy-waiting (`while !ready {}`) CPU 100% নষ্ট করে। Bounded blocking queue, thread pool,
//!   এবং producer-consumer systems-এ `Condvar` ব্যবহার করে thread-কে sleep করানো হয়।
//!
//! ## Core Concepts:
//! - `Condvar` সবসময় একটি `Mutex<T>`-এর সাথে জোড়া বেঁধে কাজ করে।
//! - **Spurious Wakeup**: OS কখনো কখনো signal ছাড়াই thread জাগিয়ে দিতে পারে! তাই `condvar.wait()`
//!   সবসময় `while !condition` লুপের ভেতরে কল করতে হয় (কখনো `if` নয়)।

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

/// Condvar দিয়ে তৈরি একটি Thread-Safe Bounded Blocking Queue।
pub struct BoundedQueue<T> {
    capacity: usize,
    queue: Mutex<VecDeque<T>>,
    not_empty: Condvar,
    not_full: Condvar,
}

impl<T> BoundedQueue<T> {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            queue: Mutex::new(VecDeque::with_capacity(capacity)),
            not_empty: Condvar::new(),
            not_full: Condvar::new(),
        }
    }

    pub fn push(&self, item: T) {
        let mut q = self.queue.lock().unwrap();
        // Spurious wakeup সামলাতে while লুপ বাধ্যতামূলক!
        while q.len() >= self.capacity {
            q = self.not_full.wait(q).unwrap();
        }
        q.push_back(item);
        self.not_empty.notify_one();
    }

    pub fn pop(&self) -> T {
        let mut q = self.queue.lock().unwrap();
        while q.is_empty() {
            q = self.not_empty.wait(q).unwrap();
        }
        let item = q.pop_front().unwrap();
        self.not_full.notify_one();
        item
    }
}

fn main() {
    let bq = Arc::new(BoundedQueue::new(2));
    let p = Arc::clone(&bq);
    let producer = thread::spawn(move || {
        for i in 1..=5 {
            p.push(i);
            println!("Produced: {}", i);
        }
    });

    let c = Arc::clone(&bq);
    let consumer = thread::spawn(move || {
        let mut sum = 0;
        for _ in 1..=5 {
            let v = c.pop();
            println!("Consumed: {}", v);
            sum += v;
        }
        sum
    });

    producer.join().unwrap();
    println!("Consumed sum: {}", consumer.join().unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bounded_blocking_queue() {
        let q = Arc::new(BoundedQueue::new(2));
        let q_prod = Arc::clone(&q);
        let prod = thread::spawn(move || {
            for i in 0..10 {
                q_prod.push(i);
            }
        });
        let mut out = Vec::new();
        for _ in 0..10 {
            out.push(q.pop());
        }
        prod.join().unwrap();
        assert_eq!(out, (0..10).collect::<Vec<_>>());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Classic Interview Question: "Why `while` instead of `if` around `Condvar::wait`?"
//    উত্তর: (a) Spurious wakeups, এবং (b) অন্য আরেকটি woken thread আগেই queue খালি করে ফেলতে পারে।
// 2. Rust-এ `Condvar::wait_while` ও `wait_timeout_while` বিল্ট-ইন আছে যা কোড আরও পরিষ্কার করে।
