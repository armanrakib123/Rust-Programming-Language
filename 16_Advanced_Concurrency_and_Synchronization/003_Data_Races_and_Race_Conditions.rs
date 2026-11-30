//! # 003: Data Races and Race Conditions (ডেটা রেস বনাম রেস কন্ডিশন)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Google/FAANG Concurrency ইন্টারভিউয়ের ক্লাসিক প্রশ্ন: "Rust কি সব ধরনের Race Condition আটকায়?"
//! - উত্তর: **না!** Rust compile-time-এ **Data Race** (Undefined Behavior) আটকায়, কিন্তু
//!   **Logical Race Condition** (যেমন Check-Then-Act bug বা Deadlock) আটকাতে পারে না!
//!
//! ## Core Concepts:
//! - **Data Race**: 2+ threads একই memory-তে access করে, অন্তত একটি write হয়, এবং কোনো synchronization নেই।
//! - **Race Condition**: একাধিক thread-এর execution timing/order-এর ওপর প্রোগ্রামের logic ভুল হওয়া।

use std::sync::{Arc, Mutex};
use std::thread;

/// Check-Then-Act Logical Race Condition-এর উদাহরণ এবং তার সঠিক Atomic/Lock সমাধান।
pub struct BankAccount {
    balance: Mutex<i64>,
}

impl BankAccount {
    pub fn new(initial: i64) -> Self {
        Self {
            balance: Mutex::new(initial),
        }
    }

    /// ভুল উপায় (Check-Then-Act দুটি আলাদা lock scope-এ হলে race condition হয়):
    /// ১ম thread balance চেক করে দেখল 100 আছে, lock ছাড়ল; ২য় thread টাকা তুলে নিল; ১ম thread আবার তুললে negative!
    /// সঠিক উপায়: Check এবং Act একই critical section (একটিই lock guard)-এর ভেতরে করা।
    pub fn withdraw_atomic(&self, amount: i64) -> bool {
        let mut bal = self.balance.lock().unwrap();
        if *bal >= amount {
            *bal -= amount;
            true
        } else {
            false
        }
    }

    pub fn balance(&self) -> i64 {
        *self.balance.lock().unwrap()
    }
}

fn main() {
    let acc = Arc::new(BankAccount::new(100));
    let mut handles = Vec::new();

    for i in 0..5 {
        let a = Arc::clone(&acc);
        handles.push(thread::spawn(move || {
            let ok = a.withdraw_atomic(40);
            println!("Thread {} withdraw 40 -> {}", i, ok);
        }));
    }

    for h in handles {
        h.join().unwrap();
    }
    println!("Final balance (never negative!): {}", acc.balance());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_overdraw_under_concurrency() {
        let acc = Arc::new(BankAccount::new(100));
        let mut success_count = 0;
        let handles: Vec<_> = (0..10)
            .map(|_| {
                let a = Arc::clone(&acc);
                thread::spawn(move || a.withdraw_atomic(30))
            })
            .collect();

        for h in handles {
            if h.join().unwrap() {
                success_count += 1;
            }
        }
        assert_eq!(success_count, 3);
        assert_eq!(acc.balance(), 10);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Safe Rust guarantees **Data-Race Freedom** (memory safety), NOT **Race-Condition Freedom**।
// 2. Database/Distributed systems-এও একই Check-Then-Act বাগ হয়; সমাধান: `SELECT ... FOR UPDATE` বা Atomic CAS।
