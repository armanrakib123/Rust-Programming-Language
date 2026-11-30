//! # 008: `Mutex` for Mutual Exclusion (`std::sync::Mutex`)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! C/C++ বা Java-তে Mutex সাধারণত আলাদা একটি lock object হিসেবে থাকে এবং developer ভুলে গেলে
//! lock না নিয়েই shared data access করা সম্ভব হয় (যা silent corruption ঘটায়)।
//! Rust-এর `Mutex<T>` ডেটাকে নিজের ভেতরে wrap করে রাখে (`Mutex` owns `T`)! ফলে `lock()` কল না করে
//! `T`-কে access করা Type System দ্বারা অসম্ভব — এটি Google-স্তরের API design-এর অন্যতম সেরা উদাহরণ।
//!
//! ## Core Concepts:
//! - **RAII (`MutexGuard<T>`)**: `lock()` সফল হলে `MutexGuard<T>` পাওয়া যায় যা `Deref` ও `DerefMut`
//!   implement করে। Guard scope থেকে বের হলেই (`Drop`) lock স্বয়ংক্রিয়ভাবে unlock হয়।
//! - **Mutex Poisoning**: কোনো thread lock ধরা অবস্থায় panic করলে Rust-এ Mutex "poisoned" হয়ে যায়,
//!   যাতে অন্য thread অসম্পূর্ণ/corrupted invariant দেখে না ফেলে।
//! - **`try_lock()`**: Non-blocking ভাবে lock নেওয়ার চেষ্টা করে (`Err(TryLockError::WouldBlock)` দেয়)।

use std::sync::{Arc, Mutex, TryLockError};
use std::thread;

/// একটি thread-safe Bank Account যা Mutex দিয়ে balance invariant রক্ষা করে।
struct BankAccount {
    balance: Mutex<i64>,
}

impl BankAccount {
    fn new(initial: i64) -> Self {
        Self {
            balance: Mutex::new(initial),
        }
    }

    fn deposit(&self, amount: i64) {
        let mut guard = self.balance.lock().expect("Account lock poisoned");
        *guard += amount;
    }

    fn withdraw(&self, amount: i64) -> Result<i64, &'static str> {
        let mut guard = self.balance.lock().expect("Account lock poisoned");
        if *guard < amount {
            return Err("Insufficient funds");
        }
        *guard -= amount;
        Ok(*guard)
    }

    /// `try_lock` ব্যবহার করে lock busy থাকলে block না হয়ে দ্রুত fallback রিটার্ন করে।
    fn try_read_balance(&self) -> Option<i64> {
        match self.balance.try_lock() {
            Ok(guard) => Some(*guard),
            Err(TryLockError::WouldBlock) => None,
            Err(TryLockError::Poisoned(p)) => Some(*p.into_inner()),
        }
    }
}

fn main() {
    let account = Arc::new(BankAccount::new(1000));
    let mut handles = Vec::new();

    for i in 0..5 {
        let acc = Arc::clone(&account);
        handles.push(thread::spawn(move || {
            acc.deposit(200);
            if i % 2 == 0 {
                let _ = acc.withdraw(150);
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    println!("Final balance: {:?}", account.try_read_balance());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_concurrent_deposits_and_withdrawals() {
        let acc = Arc::new(BankAccount::new(500));
        let mut handles = Vec::new();
        for _ in 0..10 {
            let a = Arc::clone(&acc);
            handles.push(thread::spawn(move || {
                a.deposit(100);
                a.withdraw(50).unwrap();
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
        assert_eq!(acc.try_read_balance(), Some(1000));
    }

    #[test]
    fn test_try_lock_while_held() {
        let acc = BankAccount::new(100);
        let _held_guard = acc.balance.lock().unwrap();
        // একই thread-এ আবার lock() করলে deadlock হতো, কিন্তু try_lock() নিরাপদে None দেয়
        assert_eq!(acc.try_read_balance(), None);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Self-Deadlock Pitfall: `std::sync::Mutex` reentrant নয়! একই thread দ্বিতীয়বার `.lock()` করলে
//    নিজেই নিজেকে চিরতরে block করে ফেলবে। সমাধান: `drop(guard)` দিয়ে আগে unlock করা বা ছোট scope `{ ... }` ব্যবহার।
// 2. Performance Tip: `parking_lot::Mutex` (external crate) std Mutex-এর চেয়ে ছোট (1 byte) এবং দ্রুত,
//    এবং poisoning করে না; তবে `std::sync::Mutex` zero-dependency ও poison safety দেয়।
// 3. `Mutex<T>` `Sync` হয় এমনকি `T` শুধু `Send` হলেও (`!Sync`), কারণ Mutex একবারে একজনকেই access দেয়!
