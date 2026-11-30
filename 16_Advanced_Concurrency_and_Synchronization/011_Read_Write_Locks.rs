//! # 011: Read-Write Locks (`std::sync::RwLock`)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Read-heavy workloads (যেমন routing tables, feature flags, in-memory config cache)-এ
//!   `Mutex` সবার জন্য exclusive lock নেয়, ফলে concurrent reads আটকে যায়।
//! - `RwLock` একাধিক concurrent reader-কে অনুমতি দেয়, কেবল writer এলেই exclusive lock নেয়।
//!
//! ## Core Concepts:
//! - **Multiple Readers OR One Writer** (Borrow Checker-এর নিয়মের runtime রূপ!)।
//! - Write Starvation: অবিচ্ছিন্ন read চলতে থাকলে কিছু OS-এ writer অপেক্ষা করতে থাকতে পারে।

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::thread;

/// Read-heavy Feature Flag Store using `RwLock`।
pub struct FeatureStore {
    flags: RwLock<HashMap<String, bool>>,
}

impl FeatureStore {
    pub fn new() -> Self {
        Self {
            flags: RwLock::new(HashMap::new()),
        }
    }

    pub fn set_flag(&self, name: &str, enabled: bool) {
        let mut w = self.flags.write().unwrap();
        w.insert(name.to_string(), enabled);
    }

    pub fn is_enabled(&self, name: &str) -> bool {
        let r = self.flags.read().unwrap();
        *r.get(name).unwrap_or(&false)
    }
}

fn main() {
    let store = Arc::new(FeatureStore::new());
    store.set_flag("new_checkout", true);

    let readers: Vec<_> = (0..4)
        .map(|id| {
            let s = Arc::clone(&store);
            thread::spawn(move || {
                let enabled = s.is_enabled("new_checkout");
                println!("Reader {} sees new_checkout = {}", id, enabled);
            })
        })
        .collect();

    for r in readers {
        r.join().unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rwlock_concurrent_reads_and_write() {
        let store = Arc::new(FeatureStore::new());
        store.set_flag("dark_mode", false);
        assert!(!store.is_enabled("dark_mode"));
        store.set_flag("dark_mode", true);
        assert!(store.is_enabled("dark_mode"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Deadlock Pitfall: একই thread-এ `.read()` ধরে রেখে `.write()` কল করলে **নিশ্চিত Deadlock** হয়!
// 2. কখনো কখনো খুব ছোট critical section-এ (কয়েকটি integer read) `Mutex` `RwLock`-এর চেয়ে
//    দ্রুত হয়, কারণ `RwLock`-এ reader count আপডেট করতে বেশি atomic overhead লাগে।
