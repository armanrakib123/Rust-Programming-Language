//! # 003: HashMap and HashSet Problems (হ্যাশম্যাপ ও হ্যাশসেট সমস্যা)
//!
//! ## কেন এটি FAANG ও CP-এর জন্য গুরুত্বপূর্ণ:
//! - Two Sum, Group Anagrams, Longest Consecutive Sequence, Subarray Sum Equals K —
//!   সবগুলোই $O(n)$ সময়ে HashMap/HashSet দিয়ে সমাধান হয়।
//!
//! ## Time & Space Complexity:
//! - Two Sum: Time $O(n)$, Space $O(n)$
//! - Subarray Sum Equals K: Time $O(n)$, Space $O(n)$

use std::collections::{HashMap, HashSet};

/// 1. Classic Two Sum: একটি pass-এ complement খুঁজে বের করে।
pub fn two_sum(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    let mut seen: HashMap<i32, usize> = HashMap::with_capacity(nums.len());
    for (i, &val) in nums.iter().enumerate() {
        let need = target - val;
        if let Some(&j) = seen.get(&need) {
            return Some((j, i));
        }
        seen.insert(val, i);
    }
    None
}

/// 2. Subarray Sum Equals K: Prefix sum frequency ম্যাপ ব্যবহার করে।
pub fn subarray_sum_k(nums: &[i32], k: i32) -> i32 {
    let mut prefix_counts: HashMap<i32, i32> = HashMap::new();
    prefix_counts.insert(0, 1); // Empty prefix (sum = 0) এক বার আছে

    let mut running = 0;
    let mut count = 0;
    for &x in nums {
        running += x;
        if let Some(&freq) = prefix_counts.get(&(running - k)) {
            count += freq;
        }
        *prefix_counts.entry(running).or_insert(0) += 1;
    }
    count
}

/// 3. Longest Consecutive Sequence in O(n) using HashSet।
pub fn longest_consecutive(nums: &[i32]) -> usize {
    let set: HashSet<i32> = nums.iter().copied().collect();
    let mut best = 0;
    for &num in &set {
        // কেবল sequence-এর শুরুর উপাদান থেকেই গোনা শুরু করবো (`num - 1` সেটে না থাকলে)
        if !set.contains(&(num - 1)) {
            let mut cur = num;
            let mut streak = 1;
            while set.contains(&(cur + 1)) {
                cur += 1;
                streak += 1;
            }
            best = best.max(streak);
        }
    }
    best
}

fn main() {
    println!("Two Sum [2,7,11,15], 9: {:?}", two_sum(&[2, 7, 11, 15], 9));
    println!("Subarray sum=2 count: {}", subarray_sum_k(&[1, 1, 1], 2));
    println!("Longest consecutive [100,4,200,1,3,2]: {}", longest_consecutive(&[100, 4, 200, 1, 3, 2]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hashmap_problems() {
        assert_eq!(two_sum(&[3, 2, 4], 6), Some((1, 2)));
        assert_eq!(subarray_sum_k(&[1, 2, 3], 3), 2);
        assert_eq!(longest_consecutive(&[0, 3, 7, 2, 5, 8, 4, 6, 0, 1]), 9);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Rust-এর default `HashMap` SipHash 1-3 ব্যবহার করে যা HashDoS-safe কিন্তু একটু ধীর;
//    CP-তে `FxHashMap` বা `AHashMap` ব্যবহার করলে 2-3x গতি বাড়ে।
// 2. `HashMap::with_capacity(n)` দিলে rehashing কমে যায়।
