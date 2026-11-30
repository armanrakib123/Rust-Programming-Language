//! # 014: `HashMap<K, V>` Basics
//!
//! এই ফাইলে Rust-এর `std::collections::HashMap<K, V>` তৈরি, lookup, ownership এবং Hashing নিরাপত্তা আলোচনা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - Two Sum, Anagram, Caching, Frequency Count—প্রায় ৪০% কোডিং ইন্টারভিউ প্রশ্নে `HashMap` লাগে!
//! - Average lookup/insert Complexity: `O(1)`।
//!
//! ## Core Concepts:
//! - Default Hasher: **SipHash 1-3** (HashDoS attack থেকে সুরক্ষিত, তবে cryptographic নয়)।
//! - Key-কে অবশ্যই `Eq + Hash` trait implement করতে হবে (`f64` সরাসরি Key হতে পারে না কারণ `NaN != NaN`)।
//! - `insert(k, v)` key ও value-র ownership নেয় (যদি `Copy` না হয়)।

use std::collections::HashMap;

/// Classic FAANG Problem: Two Sum - O(n) Time, O(n) Space
pub fn two_sum(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    // Map: value -> index
    let mut seen: HashMap<i32, usize> = HashMap::with_capacity(nums.len());

    for (i, &num) in nums.iter().enumerate() {
        let complement = target - num;
        if let Some(&j) = seen.get(&complement) {
            return Some((j, i));
        }
        seen.insert(num, i);
    }
    None
}

fn main() {
    // ১. HashMap তৈরি এবং insert
    let mut scores: HashMap<String, i32> = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Red"), 50);

    // ২. Safe lookup (`.get(&key)` returns `Option<&V>`)
    let team_name = String::from("Blue");
    match scores.get(&team_name) {
        Some(score) => println!("{} team score: {}", team_name, score),
        None => println!("Team not found"),
    }

    // ৩. Tuple array থেকে `collect()` করে HashMap তৈরি
    let pairs = [("US", 1), ("BD", 880), ("IN", 91)];
    let country_codes: HashMap<&str, u16> = pairs.into_iter().collect();
    println!("Country codes: {:?}", country_codes);

    // ৪. Key overwrite আচরণ (পুরনো value return করে)
    let old_val = scores.insert(String::from("Blue"), 25);
    println!("Replaced Blue's old score {:?} with 25", old_val);

    // ৫. Two Sum ডেমো
    let nums = [2, 7, 11, 15];
    println!("Two sum indices for 9: {:?}", two_sum(&nums, 9));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_two_sum() {
        assert_eq!(two_sum(&[2, 7, 11, 15], 9), Some((0, 1)));
        assert_eq!(two_sum(&[3, 2, 4], 6), Some((1, 2)));
        assert_eq!(two_sum(&[1, 2, 3], 10), None);
    }

    #[test]
    fn test_hashmap_overwrite_returns_old_value() {
        let mut map = HashMap::new();
        assert_eq!(map.insert("a", 1), None);
        assert_eq!(map.insert("a", 2), Some(1));
        assert_eq!(map.get("a"), Some(&2));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `HashMap` কোনো order সংরক্ষণ করে না (SipHash প্রতিবার random seed নেয়, তাই print order প্রতিবার বদলাতে পারে)।
//    Deterministic order চাইলে `BTreeMap` ব্যবহার করুন।
// 2. Integer/Trusted key-এর জন্য SipHash একটু ধীর হতে পারে; Production-এ `rustc-hash` (`FxHashMap`) বা
//    `ahash` ব্যবহার করলে lookup 2x–3x দ্রুত হয়!
// 3. `map[&key]` দিয়ে indexing করলে key না থাকলে PANIC করে; সর্বদা `map.get(&key)` ব্যবহার করুন।
