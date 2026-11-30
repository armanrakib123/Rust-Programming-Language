//! # 020: Traits & Generics Mini Project — Generic In-Memory Cache & Plugin Pipeline
//!
//! ## প্রজেক্টের উদ্দেশ্য:
//! Traits, Generics, Associated Types, `where` clauses, এবং Dynamic vs Static Dispatch একসাথে
//! প্রয়োগ করে একটি FAANG-মানের **Generic Pluggable Repository + Eviction Policy** তৈরি করা।
//!
//! ## Architecture:
//! - `EvictionPolicy` Trait (Associated Type + Static Dispatch)
//! - `StoreMetricHook` Trait Object (`Box<dyn StoreMetricHook>` — Dynamic Dispatch plugin)
//! - `CacheStore<K, V, P>` Generic Struct with `Hash + Eq` bounds

use std::collections::{HashMap, VecDeque};
use std::hash::Hash;

/// Eviction Policy Trait: কখন কোন key সরানো হবে তা নির্ধারণ করে।
pub trait EvictionPolicy<K> {
    fn on_insert(&mut self, key: &K);
    fn on_access(&mut self, key: &K);
    fn evict(&mut self) -> Option<K>;
}

/// FIFO (First-In, First-Out) Eviction Policy
pub struct FifoPolicy<K> {
    order: VecDeque<K>,
}

impl<K> FifoPolicy<K> {
    pub fn new() -> Self {
        Self { order: VecDeque::new() }
    }
}

impl<K: Clone + PartialEq> EvictionPolicy<K> for FifoPolicy<K> {
    fn on_insert(&mut self, key: &K) {
        if !self.order.contains(key) {
            self.order.push_back(key.clone());
        }
    }
    fn on_access(&mut self, _key: &K) {}
    fn evict(&mut self) -> Option<K> {
        self.order.pop_front()
    }
}

/// Dynamic Dispatch Hook: Metrics/Logging প্লাগইন।
pub trait MetricHook {
    fn record(&mut self, event: &str);
}

pub struct ConsoleAuditHook {
    pub events: Vec<String>,
}

impl MetricHook for ConsoleAuditHook {
    fn record(&mut self, event: &str) {
        self.events.push(event.to_string());
    }
}

/// Generic Cache Store: K, V এবং P-এর ওপর strict trait bounds।
pub struct CacheStore<K, V, P>
where
    K: Eq + Hash + Clone,
    P: EvictionPolicy<K>,
{
    capacity: usize,
    data: HashMap<K, V>,
    policy: P,
    hooks: Vec<Box<dyn MetricHook>>,
}

impl<K, V, P> CacheStore<K, V, P>
where
    K: Eq + Hash + Clone + std::fmt::Display,
    P: EvictionPolicy<K>,
{
    pub fn new(capacity: usize, policy: P) -> Self {
        Self {
            capacity,
            data: HashMap::new(),
            policy,
            hooks: Vec::new(),
        }
    }

    pub fn add_hook(&mut self, hook: Box<dyn MetricHook>) {
        self.hooks.push(hook);
    }

    fn notify(&mut self, msg: String) {
        for h in &mut self.hooks {
            h.record(&msg);
        }
    }

    pub fn put(&mut self, key: K, val: V) {
        if !self.data.contains_key(&key) && self.data.len() >= self.capacity {
            if let Some(victim) = self.policy.evict() {
                self.data.remove(&victim);
                self.notify(format!("EVICT:{}", victim));
            }
        }
        self.policy.on_insert(&key);
        self.notify(format!("PUT:{}", key));
        self.data.insert(key, val);
    }

    pub fn get(&mut self, key: &K) -> Option<&V> {
        if self.data.contains_key(key) {
            self.policy.on_access(key);
            self.notify(format!("HIT:{}", key));
        } else {
            self.notify(format!("MISS:{}", key));
        }
        self.data.get(key)
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }
}

fn main() {
    let mut cache = CacheStore::new(2, FifoPolicy::new());
    cache.add_hook(Box::new(ConsoleAuditHook { events: vec![] }));

    cache.put("a", 100);
    cache.put("b", 200);
    println!("Get a: {:?}", cache.get(&"a"));
    cache.put("c", 300); // 'a' evict হবে
    println!("Get a after eviction: {:?}", cache.get(&"a"));
    println!("Get c: {:?}", cache.get(&"c"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generic_cache_fifo_eviction() {
        let mut cache = CacheStore::new(2, FifoPolicy::new());
        cache.put(1, "one");
        cache.put(2, "two");
        cache.put(3, "three");
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.get(&1), None);
        assert_eq!(cache.get(&2), Some(&"two"));
        assert_eq!(cache.get(&3), Some(&"three"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Real-world Architecture: এখানে Policy-তে Static Dispatch (`P: EvictionPolicy<K>`) দিয়ে
//    hot-path zero-cost রাখা হয়েছে, আর Observability hook-এ Dynamic Dispatch (`Box<dyn MetricHook>`)
//    দিয়ে runtime extensibility রাখা হয়েছে! এটিই production Rust design-এর সেরা চর্চা।
