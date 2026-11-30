//! # 017: `BTreeMap<K, V>` এবং `BTreeSet<T>` (Sorted Collections & Range Queries)
//!
//! এই ফাইলে Sorted key-value ও set collection (`BTreeMap`, `BTreeSet`), Range Queries এবং
//! `HashMap` বনাম `BTreeMap`-এর trade-off আলোচনা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - Database Indexing, Time-series query, Consistent Hashing Ring, ও Calendar/Interval Scheduling-এ
//!   `O(log n)`-এ **Sorted Order** ও **Range Query** (`range(start..end)`) অপরিহার্য!
//! - C++-এর `std::map` হলো Red-Black Tree (pointer-heavy), কিন্তু Rust-এর `BTreeMap` হলো **B-Tree** (প্রতি node-এ একাধিক key থাকে),
//!   যা CPU Cache-friendly এবং C++ `std::map`-এর চেয়ে দ্রুত!
//!
//! ## Core Concepts:
//! - Key-কে অবশ্যই `Ord` trait implement করতে হবে।
//! - Insert, Delete, Search: `O(log n)`।
//! - `range(a..=b)`, `first_key_value()`, `last_key_value()` সাপোর্ট করে।

use std::collections::{BTreeMap, BTreeSet};

/// Consistent Hashing Ring-এর সহজ মডেল (Distributed Systems Interview Favourite)
pub struct HashRing {
    // Token position -> Node name (Sorted order-এ থাকবে)
    ring: BTreeMap<u64, String>,
}

impl HashRing {
    pub fn new() -> Self {
        Self { ring: BTreeMap::new() }
    }

    pub fn add_node(&mut self, token: u64, node_name: &str) {
        self.ring.insert(token, node_name.to_string());
    }

    /// Key-এর hash token-এর সমান বা পরবর্তী নিকটতম node খুঁজে বের করে (Clockwise lookup)
    pub fn get_node(&self, key_token: u64) -> Option<&str> {
        if self.ring.is_empty() {
            return None;
        }
        // range(key_token..) O(log n)-এ key_token থেকে বড় বা সমান প্রথম node দেয়
        if let Some((_, node)) = self.ring.range(key_token..).next() {
            Some(node.as_str())
        } else {
            // Wrap around: রিং-এর শেষ প্রান্ত পার হলে প্রথম node-এ ফিরে যাবে
            self.ring.first_key_value().map(|(_, node)| node.as_str())
        }
    }
}

fn main() {
    // ১. BTreeMap স্বয়ংক্রিয়ভাবে key অনুযায়ী sorted রাখে
    let mut events = BTreeMap::new();
    events.insert(1030, "Standup Meeting");
    events.insert(900, "Check Emails");
    events.insert(1400, "System Design Review");
    events.insert(1130, "Code Review");

    println!("Sorted Schedule:");
    for (time, event) in &events {
        println!("  {:04} -> {}", time, event);
    }

    // ২. Range Query: 10:00 থেকে 13:00 পর্যন্ত মিটিং খোঁজা (O(log n + k))
    println!("\nMeetings between 1000 and 1300:");
    for (time, event) in events.range(1000..=1300) {
        println!("  {:04} -> {}", time, event);
    }

    // ৩. BTreeSet দিয়ে Sorted Unique Leaderboard ও Min/Max
    let mut scores = BTreeSet::new();
    scores.insert(50);
    scores.insert(10);
    scores.insert(90);
    scores.insert(30);
    println!("\nMin score: {:?}, Max score: {:?}", scores.first(), scores.last());

    // ৪. Consistent Hashing Ring ডেমো
    let mut ring = HashRing::new();
    ring.add_node(100, "Node-A");
    ring.add_node(300, "Node-B");
    ring.add_node(700, "Node-C");

    println!("Key 250 routed to: {:?}", ring.get_node(250)); // Node-B
    println!("Key 850 routed to (wrap-around): {:?}", ring.get_node(850)); // Node-A
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_consistent_hash_ring() {
        let mut ring = HashRing::new();
        assert_eq!(ring.get_node(10), None);

        ring.add_node(100, "A");
        ring.add_node(500, "B");
        assert_eq!(ring.get_node(50), Some("A"));
        assert_eq!(ring.get_node(100), Some("A"));
        assert_eq!(ring.get_node(250), Some("B"));
        assert_eq!(ring.get_node(999), Some("A")); // Wrap around
    }

    #[test]
    fn test_btreeset_range() {
        let set: BTreeSet<i32> = [1, 5, 10, 15, 20].into_iter().collect();
        let in_range: Vec<i32> = set.range(5..16).copied().collect();
        assert_eq!(in_range, vec![5, 10, 15]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Interview-এ `HashMap` vs `BTreeMap` প্রশ্ন করলে বলুন:
//    - Point lookup (`O(1)`) ও unsorted data-এর জন্য `HashMap`।
//    - Sorted iteration, `min`/`max`, predecessor/successor (`range(x..)`), বা deterministic order-এর জন্য `BTreeMap`।
// 2. B-Tree-তে Hash collision-এর কোনো worst-case `O(n)` ভয় নেই—সবসময় strict `O(log n)`।
// 3. Sliding Window Median বা Calendar Booking সমস্যায় `BTreeMap`/`BTreeSet` দারুণ কাজ করে।
