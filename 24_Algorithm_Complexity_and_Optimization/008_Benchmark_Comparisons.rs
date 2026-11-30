//! # 008: Benchmark Comparisons (`HashMap` vs `BTreeMap` vs `Sorted Vec` Lookup)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - তত্ত্বগতভাবে $O(1)$ (`HashMap`) সর্বদা $O(\log n)$ (`BTreeMap` / Binary Search on `Vec`)-এর
//!   চেয়ে দ্রুত মনে হলেও, ছোট-মাঝারি $N$-এ (`< 1000`) **Sorted `Vec` + `binary_search`** অনেক সময়
//!   সবচেয়ে দ্রুত হয় — কারণ contiguous memory CPU L1 cache-এ ফিট করে!

use std::collections::{BTreeMap, HashMap};

pub fn lookup_sorted_vec<'a>(pairs: &'a [(u64, &'static str)], key: u64) -> Option<&'a str> {
    pairs
        .binary_search_by_key(&key, |&(k, _)| k)
        .ok()
        .map(|idx| pairs[idx].1)
}

fn main() {
    let data = vec![(10, "auth"), (20, "users"), (30, "orders"), (40, "billing")];
    let hm: HashMap<_, _> = data.iter().copied().collect();
    let btm: BTreeMap<_, _> = data.iter().copied().collect();

    println!("HashMap: {:?}, BTreeMap: {:?}, SortedVec: {:?}",
        hm.get(&30), btm.get(&30), lookup_sorted_vec(&data, 30));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sorted_vec_lookup() {
        let pairs = vec![(1, "one"), (5, "five"), (9, "nine")];
        assert_eq!(lookup_sorted_vec(&pairs, 5), Some("five"));
        assert_eq!(lookup_sorted_vec(&pairs, 4), None);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Read-only static/config lookup table-এ `HashMap`-এর বদলে sorted `Vec` বা `phf` (Perfect
//    Hash Function) ব্যবহার করলে RAM অনেক কমে এবং cache miss হয় না।
