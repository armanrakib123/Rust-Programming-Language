//! # 012: Mutex<T> and Arc<T> (`Arc<Mutex<T>>` দিয়ে Thread-Safe Mutation)
//!
//! `Arc<T>` একাধিক thread-এ shared ownership দেয় এবং `Mutex<T>` (Mutual Exclusion) নিশ্চিত করে
//! যে একই সময়ে কেবল একটি thread-ই ভেতরের ডেটা মিউটেট করতে পারবে।
//! Rust-এর `Mutex<T>` অন্যান্য ভাষার (C++/Java) চেয়ে আলাদা: এটি ডেটাকে **ভেতরে wrap করে**, ফলে লক না নিয়ে
//! ডেটা অ্যাক্সেস করা Compile-time-এই অসম্ভব!
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - Shared counters, In-memory rate limiters, Job queues, এবং Connection pools।
//! - Lock Poisoning এবং Deadlock এড়ানোর সঠিক কৌশল জানা।
//!
//! ## Complexity:
//! - Lock acquire/release (uncontended): ~15-30 ns; contended অবস্থায় OS thread sleep/futex-এ যায়।

use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug, Default)]
struct BankLedger {
    total_deposits: u64,
    tx_count: usize,
}

impl BankLedger {
    fn record_deposit(&mut self, amount: u64) {
        self.total_deposits += amount;
        self.tx_count += 1;
    }
}

/// একাধিক thread সমান্তরালে নিরাপদে `Arc<Mutex<BankLedger>>` আপডেট করে।
fn concurrent_deposits(threads: usize, deposits_per_thread: usize, amount: u64) -> (u64, usize) {
    let ledger = Arc::new(Mutex::new(BankLedger::default()));
    let mut handles = Vec::with_capacity(threads);

    for _ in 0..threads {
        let ledger_ref = Arc::clone(&ledger);
        handles.push(thread::spawn(move || {
            for _ in 0..deposits_per_thread {
                // `lock()` একটি `MutexGuard<BankLedger>` রিটার্ন করে।
                // এই ব্লকের শেষে বা সেমিকোলনে guard drop হলে স্বয়ংক্রিয়ভাবে unlock হয় (RAII)!
                let mut guard = ledger_ref.lock().expect("Mutex poisoned");
                guard.record_deposit(amount);
                // টিপস: heavy কাজ করার আগে `drop(guard)` করে দ্রুত lock ছেড়ে দেওয়া ভালো!
            }
        }));
    }

    for h in handles {
        h.join().expect("Thread failed");
    }

    let final_guard = ledger.lock().expect("Mutex poisoned");
    (final_guard.total_deposits, final_guard.tx_count)
}

fn main() {
    let (total, count) = concurrent_deposits(8, 1000, 10);
    println!("মোট জমা: {} টাকা, লেনদেন সংখ্যা: {}", total, count);

    // Deadlock না করে দুটি Mutex লক করার উপায়: সবসময় নির্ধারিত অর্ডারে (Lock Ordering) লক নেওয়া!
    let m1 = Arc::new(Mutex::new(10));
    let m2 = Arc::new(Mutex::new(20));
    {
        let g1 = m1.lock().unwrap();
        let g2 = m2.lock().unwrap();
        println!("Lock ordering-সহ যোগফল: {}", *g1 + *g2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_concurrent_mutex_updates_have_no_lost_updates() {
        let (total, count) = concurrent_deposits(4, 2500, 2);
        assert_eq!(count, 10_000);
        assert_eq!(total, 20_000);
    }

    #[test]
    fn test_mutex_poisoning_recovery() {
        let data = Arc::new(Mutex::new(vec![1, 2]));
        let data_clone = Arc::clone(&data);

        let handle = thread::spawn(move || {
            let mut g = data_clone.lock().unwrap();
            g.push(3);
            panic!("লক ধরা অবস্থায় ইচ্ছাকৃত panic!");
        });
        assert!(handle.join().is_err());

        // অন্য thread panic করায় Mutex এখন "poisoned", তবে `into_inner()` দিয়ে ডেটা উদ্ধার করা যায়
        let err = data.lock().unwrap_err();
        let recovered = err.into_inner();
        assert_eq!(*recovered, vec![1, 2, 3]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. Rust Deadlock ঠেকায় না! দুইটি thread যদি বিপরীত ক্রমে দুটি Mutex লক করে বা একই thread-এ
//    অজান্তে দুবার `m.lock()` কল হয়, তবে Deadlock হবে (std::sync::Mutex re-entrant নয়!)।
// ২. Async কোডে (Tokio): যদি `.await` জুড়ে `std::sync::MutexGuard` ধরে রাখেন, তবে thread ব্লক হবে এবং
//    Send bound error বা deadlock হতে পারে। ছোট critical section হলে `std::sync::Mutex` (`.await` ছাড়া) দ্রুত,
//    আর `.await`-এর ভেতর লক ধরে রাখতে হলে `tokio::sync::Mutex` ব্যবহার করতে হয়।
// ৩. শুধু একটি সংখ্যা বা flag আপডেট করতে `Mutex<usize>`-এর চেয়ে `AtomicUsize` অনেক দ্রুত (Lock-free)।
