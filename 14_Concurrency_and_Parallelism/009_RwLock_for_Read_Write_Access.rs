//! # 009: `RwLock` for Read-Write Access (`std::sync::RwLock`)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! Search index, Feature Flags, DNS cache, এবং Auth public keys-এর মতো সিস্টেমে
//! ৯৯% অপারেশন হলো Read এবং মাত্র ১% হলো Write। `Mutex` ব্যবহার করলে দুজন Reader-ও
//! একসাথে পড়তে পারে না (unnecessary serialization)। `RwLock` (Read-Write Lock) একাধিক
//! Reader-কে একসাথে parallel read করতে দেয়, কিন্তু Writer এলে exclusive access দেয়।
//!
//! ## Core Concepts:
//! - **Multiple Readers OR Single Writer**: Borrowing rules (`&T` vs `&mut T`)-এর runtime সংস্করণ।
//! - **`read()`**: `RwLockReadGuard<T>` দেয় (shared read access)।
//! - **`write()`**: `RwLockWriteGuard<T>` দেয় (exclusive write access)।
//! - **Writer Starvation**: কিছু OS implementation-এ ক্রমাগত নতুন reader এলে writer দীর্ঘক্ষণ অপেক্ষায় থাকতে পারে।

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::thread;

/// Read-heavy Feature Flag Store যা `RwLock` ব্যবহার করে concurrent reads স্কেল করে।
struct FeatureFlagStore {
    flags: RwLock<HashMap<String, bool>>,
}

impl FeatureFlagStore {
    fn new() -> Self {
        let mut initial = HashMap::new();
        initial.insert("dark_mode".to_string(), true);
        initial.insert("new_checkout".to_string(), false);
        Self {
            flags: RwLock::new(initial),
        }
    }

    /// একাধিক thread একসাথে এই method কল করলেও কেউ কাউকে block করবে না!
    fn is_enabled(&self, key: &str) -> bool {
        let guard = self.flags.read().expect("RwLock poisoned");
        *guard.get(key).unwrap_or(&false)
    }

    /// Write করার সময় সব active reader শেষ হওয়ার পর exclusive lock পাওয়া যায়।
    fn set_flag(&self, key: &str, enabled: bool) {
        let mut guard = self.flags.write().expect("RwLock poisoned");
        guard.insert(key.to_string(), enabled);
    }
}

fn main() {
    let store = Arc::new(FeatureFlagStore::new());
    let mut handles = Vec::new();

    // ৬টি concurrent reader thread তৈরি করা হচ্ছে
    for id in 0..6 {
        let s = Arc::clone(&store);
        handles.push(thread::spawn(move || {
            let enabled = s.is_enabled("dark_mode");
            println!("Reader {}: dark_mode = {}", id, enabled);
        }));
    }

    // ১টি writer thread flag আপডেট করছে
    {
        let s = Arc::clone(&store);
        handles.push(thread::spawn(move || {
            s.set_flag("new_checkout", true);
            println!("Writer: enabled new_checkout");
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    println!("Final new_checkout status: {}", store.is_enabled("new_checkout"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multiple_simultaneous_readers_allowed() {
        let store = FeatureFlagStore::new();
        // একই thread-এ দুটি read guard একসাথে নেওয়া যায় (deadlock হয় না)
        let r1 = store.flags.read().unwrap();
        let r2 = store.flags.read().unwrap();
        assert_eq!(r1.get("dark_mode"), Some(&true));
        assert_eq!(r2.get("new_checkout"), Some(&false));
    }

    #[test]
    fn test_write_updates_flag() {
        let store = FeatureFlagStore::new();
        assert!(!store.is_enabled("new_checkout"));
        store.set_flag("new_checkout", true);
        assert!(store.is_enabled("new_checkout"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Lock Upgrade Deadlock (সবচেয়ে সাধারণ bug!): একজন thread `read()` lock ধরে রেখে তার ভেতরে
//    `write()` কল করলে চিরতরে deadlock হবে (কারণ `write()` নিজেই নিজের `read()` শেষ হওয়ার অপেক্ষা করবে)।
//    সমাধান: আগে `drop(read_guard)` করুন, তারপর `write()` নিন এবং condition re-check করুন!
// 2. Mutex vs RwLock Benchmark: খুব ছোট critical section-এ (যেমন শুধু একটি `u64` বা ছোট struct পড়া)
//    `RwLock`-এর atomic bookkeeping overhead `Mutex`-এর চেয়ে ধীর হতে পারে। সবসময় profile করে বেছে নিন।
// 3. Read-Copy-Update (RCU) বা `arc-swap`: Extreme read-heavy সিস্টেমে lockless read-এর জন্য ব্যবহৃত হয়।
