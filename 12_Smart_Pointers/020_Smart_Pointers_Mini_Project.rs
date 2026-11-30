//! # 020: Smart Pointers Mini Project (Thread-Safe In-Memory Cache with Observer & Metrics)
//!
//! এই মিনি প্রজেক্টে আমরা Smart Pointers-এর বাস্তব প্রয়োগ দেখব: একটি **Concurrent Cache System**, যেখানে:
//! - `Arc<RwLock<HashMap<...>>>`: একাধিক thread-এ দ্রুত Concurrent Read ও নিরাপদ Write।
//! - `Cow<'_, str>`: Cache lookup-এ অপ্রয়োজনীয় String allocation কমানো।
//! - `Weak<dyn CacheObserver>`: Observer প্যাটার্ন, যেখানে Observer ড্রপ হয়ে গেলে Cache কোনো মেমরি লিক করে না!
//! - `Box<dyn CacheObserver>`: Runtime polymorphism।
//!
//! ## Complexity:
//! - `get`: O(1) average HashMap lookup + Shared Read Lock।
//! - `put`: O(1) amortized + Exclusive Write Lock + Weak observer notification।

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock, Weak};
use std::thread;

/// ক্যাশ ইভেন্ট শোনার জন্য Observer Trait (Thread-safe হতে `Send + Sync` আবশ্যক)।
trait CacheObserver: Send + Sync {
    fn on_event(&self, event: &str);
}

struct AuditLogger {
    logs: Mutex<Vec<String>>,
}

impl AuditLogger {
    fn new() -> Self {
        Self {
            logs: Mutex::new(Vec::new()),
        }
    }

    fn snapshot(&self) -> Vec<String> {
        self.logs.lock().unwrap().clone()
    }
}

impl CacheObserver for AuditLogger {
    fn on_event(&self, event: &str) {
        self.logs.lock().unwrap().push(event.to_string());
    }
}

/// প্রোডাকশন-স্টাইল Concurrent Cache Engine।
struct ConcurrentCache {
    store: RwLock<HashMap<String, Arc<str>>>,
    // Weak রেফারেন্স রাখায় Observer মারা গেলে Cache নিজেই লিস্ট থেকে পরিষ্কার করে দেবে!
    observers: Mutex<Vec<Weak<dyn CacheObserver>>>,
}

impl ConcurrentCache {
    fn new() -> Self {
        Self {
            store: RwLock::new(HashMap::new()),
            observers: Mutex::new(Vec::new()),
        }
    }

    fn subscribe(&self, observer: &Arc<dyn CacheObserver>) {
        self.observers.lock().unwrap().push(Arc::downgrade(observer));
    }

    fn notify(&self, event: &str) {
        let mut guard = self.observers.lock().unwrap();
        // কেবল জীবিত (upgradable) observer-দের নোটিফাই করে, মৃত Weakগুলো retain দিয়ে ছাঁটাই করে!
        guard.retain(|weak| {
            if let Some(obs) = weak.upgrade() {
                obs.on_event(event);
                true
            } else {
                false
            }
        });
    }

    fn put(&self, key: Cow<'_, str>, value: &str) {
        {
            let mut map = self.store.write().unwrap();
            map.insert(key.as_ref().to_string(), Arc::from(value));
        } // নোটিফাই করার আগে Write Lock ছেড়ে দেওয়া হলো (Deadlock এড়াতে গুরুত্বপূর্ণ!)
        self.notify(&format!("PUT {}", key));
    }

    /// `Arc<str>` রিটার্ন করায় caller কোনো String কপি না করেই O(1)-এ ভ্যালু শেয়ার করতে পারে।
    fn get(&self, key: &str) -> Option<Arc<str>> {
        let map = self.store.read().unwrap();
        map.get(key).map(Arc::clone)
    }
}

fn main() {
    let cache = Arc::new(ConcurrentCache::new());
    let logger = Arc::new(AuditLogger::new());

    // `Arc<AuditLogger>` কে `Arc<dyn CacheObserver>`-এ Coerce করে সাবস্ক্রাইব করা
    let observer_handle: Arc<dyn CacheObserver> = logger.clone();
    cache.subscribe(&observer_handle);

    // সমান্তরালে কয়েকটি Writer ও Reader thread চালানো
    let mut handles = Vec::new();
    for i in 0..4 {
        let c = Arc::clone(&cache);
        handles.push(thread::spawn(move || {
            let key = Cow::Owned(format!("user:{}", i));
            c.put(key, &format!("UserName_{}", i));
        }));
    }
    for h in handles {
        h.join().unwrap();
    }

    println!("user:2 => {:?}", cache.get("user:2"));
    println!("Audit Logs: {:?}", logger.snapshot());

    // এখন logger ও observer_handle drop করলে Weak auto-cleanup কাজ করবে
    drop(observer_handle);
    drop(logger);
    cache.put(Cow::Borrowed("session:anon"), "guest");
    println!("Observer drop-এর পর সক্রিয় observer সংখ্যা: {}", cache.observers.lock().unwrap().len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_put_get_and_weak_observer_cleanup() {
        let cache = ConcurrentCache::new();
        let logger = Arc::new(AuditLogger::new());
        let obs: Arc<dyn CacheObserver> = logger.clone();
        cache.subscribe(&obs);

        cache.put(Cow::Borrowed("k1"), "v1");
        assert_eq!(cache.get("k1").as_deref(), Some("v1"));
        assert_eq!(logger.snapshot(), vec!["PUT k1"]);

        // Observer সব strong ref ড্রপ হলে পরের notify-তে লিস্ট থেকে বাদ পড়বে
        drop(obs);
        drop(logger);
        cache.put(Cow::Borrowed("k2"), "v2");
        assert_eq!(cache.observers.lock().unwrap().len(), 0);
    }

    #[test]
    fn test_concurrent_reads_and_writes() {
        let cache = Arc::new(ConcurrentCache::new());
        let mut threads = Vec::new();
        for i in 0..8 {
            let c = Arc::clone(&cache);
            threads.push(thread::spawn(move || {
                c.put(Cow::Owned(format!("k{}", i)), "ok");
                assert_eq!(c.get(&format!("k{}", i)).as_deref(), Some("ok"));
            }));
        }
        for t in threads {
            t.join().unwrap();
        }
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. লক্ষ করুন: `put()` ফাংশনে `notify()` কল করার আগেই `self.store.write()`-এর lock ছেড়ে দেওয়া হয়েছে।
//    যদি লক ধরে রেখে observer-কে কল করা হতো এবং observer আবার `cache.get()` কল করত, তবে সাথে সাথে **Deadlock** হতো!
// ২. `Weak` + `Vec::retain` প্যাটার্ন ইভেন্ট-ড্রিভেন সিস্টেমে memory leak ঠেকানোর সেরা উপায়।
// ৩. `Arc<str>` ব্যবহার করে read path-এ String clone এড়ানো হয়েছে।
