//! # 013: RwLock<T> and Arc<T> (Multiple Readers, Single Writer)
//!
//! `RwLock<T>` (Read-Write Lock) একসাথে অসংখ্য Reader (`read()`) কে সমান্তরালে পড়ার অনুমতি দেয়,
//! কিন্তু Writer (`write()`) কেবল তখনই প্রবেশ করতে পারে যখন কোনো Reader বা অন্য Writer নেই।
//! এটি ঠিক Rust-এর Borrow Checker-এর নিয়ম (`&T` একাধিক হতে পারে, `&mut T` কেবল একটি) Runtime-এ প্রয়োগ করে!
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - Read-heavy সিস্টেম (যেমন ৯৯% read, ১% write): Feature flags, DNS/Routing cache, Rate-limit rules।
//! - `Mutex` বনাম `RwLock` কখন বেছে নিতে হবে তা সিস্টেম ডিজাইন ইন্টারভিউতে প্রায়ই জিজ্ঞাসা করা হয়।
//!
//! ## Complexity & Pitfalls:
//! - Read contention কম থাকলে `RwLock` দারুণ scale করে; কিন্তু write-heavy হলে `Mutex`-এর চেয়ে ধীর হতে পারে
//!   এবং **Writer Starvation** হতে পারে (অবিরাম reader আসতে থাকলে writer অপেক্ষা করতেই থাকে)।

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::thread;

struct FeatureFlags {
    flags: RwLock<HashMap<String, bool>>,
}

impl FeatureFlags {
    fn new() -> Self {
        let mut initial = HashMap::new();
        initial.insert("dark_mode".to_string(), false);
        initial.insert("fast_checkout".to_string(), true);
        Self {
            flags: RwLock::new(initial),
        }
    }

    /// অনেক thread একই সাথে এটি কল করতে পারে (Shared Read Lock)।
    fn is_enabled(&self, key: &str) -> bool {
        let guard = self.flags.read().expect("RwLock read poisoned");
        *guard.get(key).unwrap_or(&false)
    }

    /// এক্সক্লুসিভ Write Lock নেয়—এই সময় সব নতুন reader ও writer অপেক্ষা করবে।
    fn set_flag(&self, key: &str, enabled: bool) {
        let mut guard = self.flags.write().expect("RwLock write poisoned");
        guard.insert(key.to_string(), enabled);
    }
}

fn main() {
    let store = Arc::new(FeatureFlags::new());

    // ৪টি Reader thread এবং ১টি Writer thread চালু করা হলো
    let mut handles = Vec::new();
    for i in 0..4 {
        let s = Arc::clone(&store);
        handles.push(thread::spawn(move || {
            let enabled = s.is_enabled("fast_checkout");
            println!("Reader-{}: fast_checkout = {}", i, enabled);
        }));
    }

    {
        let s = Arc::clone(&store);
        handles.push(thread::spawn(move || {
            s.set_flag("dark_mode", true);
            println!("Writer: dark_mode সক্রিয় করা হয়েছে");
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    println!("সব thread শেষে dark_mode = {}", store.is_enabled("dark_mode"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multiple_concurrent_reads_allowed() {
        let lock = RwLock::new(42);
        let r1 = lock.read().unwrap();
        let r2 = lock.read().unwrap();
        assert_eq!(*r1 + *r2, 84);
        // r1, r2 বেঁচে থাকতে try_write() অবশ্যই ব্যর্থ হবে (WouldBlock)
        assert!(lock.try_write().is_err());
    }

    #[test]
    fn test_feature_flag_update() {
        let flags = FeatureFlags::new();
        assert!(!flags.is_enabled("dark_mode"));
        flags.set_flag("dark_mode", true);
        assert!(flags.is_enabled("dark_mode"));
        assert!(!flags.is_enabled("non_existent"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. মারাত্মক Deadlock ফাঁদ (Lock Upgrade):
//    একই thread-এ `let r = lock.read().unwrap();` ধরে রেখে `lock.write()` কল করলে নিশ্চিত Deadlock!
//    সমাধান: আগে `drop(r);` করুন, তারপর `lock.write()` নিন।
// ২. `RwLock` তখনই ব্যবহার করুন যখন Read-এর কাজ কিছুটা সময়সাপেক্ষ এবং Read:Write অনুপাত খুব বেশি (যেমন > 90:10)।
//    অল্প কয়েক ন্যানোসেকেন্ডের জন্য হলে `Mutex` বা `parking_lot::Mutex` প্রায়ই বেশি দ্রুত হয়।
// ৩. Linux (glibc pthread_rwlock)-এ OS ভেদে reader-preference বা writer-preference আলাদা হতে পারে;
//    অনেক production সিস্টেম fair/predictable আচরণের জন্য `parking_lot::RwLock` ব্যবহার করে।
