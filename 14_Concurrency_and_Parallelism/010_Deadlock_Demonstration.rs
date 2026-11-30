//! # 010: Deadlock Demonstration & Prevention (ডেডলক প্রদর্শন ও প্রতিরোধ)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! Rust compiler আপনার কোড থেকে Data Race ও Memory Unsafety আটকাতে পারে, কিন্তু
//! **Deadlock** আটকাতে পারে না (কারণ Deadlock memory-safe, শুধু program চিরতরে আটকে যায়!)।
//! Production microservices-এ ভুল lock ordering পুরো service-কে freeze করে দিতে পারে।
//!
//! ## Core Concepts (Coffman's 4 Conditions for Deadlock):
//! 1. Mutual Exclusion (অন্তত একটি resource non-shareable)
//! 2. Hold and Wait (একটি lock ধরে আরেকটির জন্য অপেক্ষা)
//! 3. No Preemption (জোর করে lock কেড়ে নেওয়া যায় না)
//! 4. Circular Wait (Thread A চায় B-এর lock, Thread B চায় A-এর lock)
//!
//! ## Prevention Strategy:
//! - **Lock Ordering (Canonical Ordering)**: সব thread সবসময় একই ক্রমে (যেমন `id` ছোট থেকে বড়) lock নেবে।

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

struct Account {
    id: u64,
    balance: Mutex<i64>,
}

/// ভুল পদ্ধতি (Deadlock ঝুঁকিপূর্ণ — এখানে চালানো হবে না, শুধু ব্যাখ্যা):
/// Thread 1: `transfer(A, B)` -> locks A, then tries to lock B
/// Thread 2: `transfer(B, A)` -> locks B, then tries to lock A -> Circular Wait -> DEADLOCK!
#[allow(dead_code)]
fn unsafe_transfer_prone_to_deadlock(from: &Account, to: &Account, amount: i64) {
    let mut g1 = from.balance.lock().unwrap();
    thread::sleep(Duration::from_millis(5));
    let mut g2 = to.balance.lock().unwrap();
    *g1 -= amount;
    *g2 += amount;
}

/// নিরাপদ পদ্ধতি: Canonical Lock Ordering (সবসময় ছোট `id`-এর lock আগে নেওয়া হয়)।
/// এর ফলে Circular Wait শর্তটি গাণিতিকভাবে ভেঙে যায়, তাই Deadlock অসম্ভব!
fn safe_transfer(from: &Account, to: &Account, amount: i64) -> Result<(), &'static str> {
    if from.id == to.id {
        return Err("Cannot transfer to the same account");
    }

    // Lock ordering নির্ধারণ করা হচ্ছে `account.id`-এর ওপর ভিত্তি করে
    let (first, second, from_is_first) = if from.id < to.id {
        (from, to, true)
    } else {
        (to, from, false)
    };

    // সব thread সর্বদা ছোট ID-এর lock আগে নেবে
    let mut guard_first = first.balance.lock().unwrap();
    let mut guard_second = second.balance.lock().unwrap();

    let (from_bal, to_bal) = if from_is_first {
        (&mut *guard_first, &mut *guard_second)
    } else {
        (&mut *guard_second, &mut *guard_first)
    };

    if *from_bal < amount {
        return Err("Insufficient balance");
    }
    *from_bal -= amount;
    *to_bal += amount;
    Ok(())
}

fn main() {
    let acc_a = Arc::new(Account { id: 1, balance: Mutex::new(1000) });
    let acc_b = Arc::new(Account { id: 2, balance: Mutex::new(1000) });

    let mut handles = Vec::new();
    // বিপরীত দিকে (A->B এবং B->A) একসাথে ২০০ বার transfer চালালেও কোনো deadlock হবে না!
    for i in 0..100 {
        let a = Arc::clone(&acc_a);
        let b = Arc::clone(&acc_b);
        handles.push(thread::spawn(move || {
            if i % 2 == 0 {
                let _ = safe_transfer(&a, &b, 10);
            } else {
                let _ = safe_transfer(&b, &a, 10);
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    let final_a = *acc_a.balance.lock().unwrap();
    let final_b = *acc_b.balance.lock().unwrap();
    println!("Safe bidirectional transfers complete! A={}, B={}, Total={}", final_a, final_b, final_a + final_b);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bidirectional_transfers_never_deadlock_and_preserve_total() {
        let a = Arc::new(Account { id: 10, balance: Mutex::new(500) });
        let b = Arc::new(Account { id: 20, balance: Mutex::new(500) });

        let mut handles = Vec::new();
        for _ in 0..50 {
            let a1 = Arc::clone(&a);
            let b1 = Arc::clone(&b);
            handles.push(thread::spawn(move || {
                safe_transfer(&a1, &b1, 5).unwrap();
            }));
            let a2 = Arc::clone(&a);
            let b2 = Arc::clone(&b);
            handles.push(thread::spawn(move || {
                safe_transfer(&b2, &a2, 5).unwrap();
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
        assert_eq!(*a.balance.lock().unwrap() + *b.balance.lock().unwrap(), 1000);
    }

    #[test]
    fn test_same_account_transfer_rejected() {
        let a = Account { id: 1, balance: Mutex::new(100) };
        assert!(safe_transfer(&a, &a, 10).is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Interview Classic: "Deadlock কীভাবে prevent করবেন?"
//    উত্তর: (a) Lock Ordering (resource ID বা memory address অনুযায়ী sort করে lock নেওয়া),
//    (b) `try_lock()` with randomized backoff, (c) একাধিক lock-এর বদলে single coarser lock বা message passing।
// 2. Single-thread Deadlock: একটি `MutexGuard` drop না করে আবার সেই Mutex-এ `lock()` কল করা।
//    সবসময় খেয়াল রাখুন `let x = mutex.lock();` এবং `if let Some(_) = mutex.lock()`-এর lifetime কখন শেষ হয়!
