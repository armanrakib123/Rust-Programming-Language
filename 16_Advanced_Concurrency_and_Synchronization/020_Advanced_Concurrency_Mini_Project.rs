//! # 020: Advanced Concurrency Mini Project — Sharded Thread-Safe Rate-Limited Job Dispatcher
//!
//! ## প্রজেক্টের উদ্দেশ্য:
//! `Send/Sync`, `AtomicU64`, `Condvar` Semaphore, Sharded `RwLock<HashMap>`, এবং Bounded Channel
//! ব্যবহার করে একটি production-grade **Concurrent Job Dispatcher + Metrics Engine** তৈরি করা।

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex, RwLock};
use std::thread;

/// Sharded Concurrent Map (Lock Striping দিয়ে contention কমানো)
pub struct ShardedMap<K, V> {
    shards: Vec<RwLock<HashMap<K, V>>>,
}

impl<K: Eq + Hash, V: Clone> ShardedMap<K, V> {
    pub fn new(num_shards: usize) -> Self {
        let count = num_shards.max(1);
        let mut shards = Vec::with_capacity(count);
        for _ in 0..count {
            shards.push(RwLock::new(HashMap::new()));
        }
        Self { shards }
    }

    fn shard_index(&self, key: &K) -> usize {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        key.hash(&mut hasher);
        (hasher.finish() as usize) % self.shards.len()
    }

    pub fn insert(&self, key: K, val: V) {
        let idx = self.shard_index(&key);
        self.shards[idx].write().unwrap().insert(key, val);
    }

    pub fn get(&self, key: &K) -> Option<V> {
        let idx = self.shard_index(key);
        self.shards[idx].read().unwrap().get(key).cloned()
    }
}

/// Simple Concurrency Limiter
pub struct Limiter {
    avail: Mutex<usize>,
    cvar: Condvar,
}

impl Limiter {
    pub fn new(max: usize) -> Self {
        Self {
            avail: Mutex::new(max),
            cvar: Condvar::new(),
        }
    }

    pub fn run_limited<F, R>(&self, f: F) -> R
    where
        F: FnOnce() -> R,
    {
        {
            let mut g = self.avail.lock().unwrap();
            while *g == 0 {
                g = self.cvar.wait(g).unwrap();
            }
            *g -= 1;
        }
        let res = f();
        {
            let mut g = self.avail.lock().unwrap();
            *g += 1;
            self.cvar.notify_one();
        }
        res
    }
}

fn main() {
    let store = Arc::new(ShardedMap::<String, u64>::new(8));
    let processed = Arc::new(AtomicU64::new(0));
    let shutdown = Arc::new(AtomicBool::new(false));
    let limiter = Arc::new(Limiter::new(2));
    let (tx, rx) = mpsc::sync_channel::<(String, u64)>(16);
    let rx = Arc::new(Mutex::new(rx));

    let workers: Vec<_> = (0..4)
        .map(|_| {
            let (st, pr, sd, lm, r) = (
                Arc::clone(&store),
                Arc::clone(&processed),
                Arc::clone(&shutdown),
                Arc::clone(&limiter),
                Arc::clone(&rx),
            );
            thread::spawn(move || loop {
                if sd.load(Ordering::Acquire) {
                    break;
                }
                let item = r.lock().unwrap().recv();
                match item {
                    Ok((k, v)) => {
                        lm.run_limited(|| {
                            st.insert(k, v * 10);
                            pr.fetch_add(1, Ordering::Relaxed);
                        });
                    }
                    Err(_) => break,
                }
            })
        })
        .collect();

    for i in 0..10 {
        tx.send((format!("job-{}", i), i)).unwrap();
    }
    drop(tx); // Channel বন্ধ করলে worker-রা বাকি কাজ শেষ করে বের হবে

    for w in workers {
        w.join().unwrap();
    }

    println!("Total processed: {}", processed.load(Ordering::Relaxed));
    println!("Sample job-5 value: {:?}", store.get(&"job-5".to_string()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sharded_map_concurrent() {
        let map = Arc::new(ShardedMap::new(4));
        let threads: Vec<_> = (0..4)
            .map(|t| {
                let m = Arc::clone(&map);
                thread::spawn(move || {
                    for i in 0..25 {
                        m.insert(t * 100 + i, i);
                    }
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        assert_eq!(map.get(&205), Some(5));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. এখানে Drop-safe guard থাকলে panic হলেও `Limiter` deadlock হবে না; production কোডে
//    সবসময় acquire/release-এর জন্য RAII Drop guard ব্যবহার করবেন।
