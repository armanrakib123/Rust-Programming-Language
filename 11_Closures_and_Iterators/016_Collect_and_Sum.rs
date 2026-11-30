//! # `collect`, `sum`, `product`, এবং Turbofish (`::<T>`)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - `.collect()` একটি অত্যন্ত polymorphic consumer—এটি `Vec`, `HashSet`, `HashMap`,
//!   `String`, `BTreeMap`, এমনকি `Result<Vec<T>, E>` ও `Option<Vec<T>>`-তেও collect করতে পারে!
//! - `.partition()` দিয়ে একক পাসে ডেটাকে দুটি collection-এ (`ok`/`err` বা `pass`/`fail`)
//!   ভাগ করা যায়।
//!
//! Core Concepts:
//! - Turbofish `::<Type>`: যখন compiler target type অনুমান করতে পারে না, তখন
//!   `.collect::<Vec<_>>()` বা `.sum::<i64>()` ব্যবহার করা হয়।
//! - `FromIterator` for `String`: `Iterator<Item = char>` বা `&str` সরাসরি `.collect::<String>()`
//!   করা যায়!
//! - `partition`: দুটি `Vec`-এ বিভক্ত করে (`(evens, odds)`), অথবা `Result`-এর জন্য ব্যবহারযোগ্য।
//!
//! Time & Space Complexity:
//! - `sum`/`product`: `O(N)` time, `O(1)` space।
//! - `collect` into `Vec`: `O(N)` time (with `size_hint` single allocation যখন upper bound জানা থাকে)।

use std::collections::{BTreeMap, HashSet};

/// `collect()`-এর বহুমুখী ব্যবহার প্রদর্শন
pub fn multi_collect_demo(pairs: &[(&str, i32)]) -> (HashSet<&str>, BTreeMap<&str, i32>, i32) {
    // ১. Unique keys সংগ্রহ (`HashSet`)
    let unique_keys: HashSet<&str> = pairs.iter().map(|&(k, _)| k).collect();

    // ২. Sorted Key-Value Map সংগ্রহ (`BTreeMap`)
    let sorted_map: BTreeMap<&str, i32> = pairs.iter().copied().collect();

    // ৩. Total sum (Turbofish সহ)
    let total = pairs.iter().map(|&(_, v)| v).sum::<i32>();

    (unique_keys, sorted_map, total)
}

/// `partition` দিয়ে একক পাসে পাস/ফেল রেকর্ড আলাদা করা
pub fn split_passing_scores(scores: &[u32], pass_mark: u32) -> (Vec<u32>, Vec<u32>) {
    scores.iter().copied().partition(|&s| s >= pass_mark)
}

fn main() {
    let data = [("cpu", 70), ("mem", 85), ("cpu", 75)];
    let (keys, map, sum) = multi_collect_demo(&data);
    println!("Unique keys: {:?}", keys);
    println!("Sorted BTreeMap (last key wins on duplicate): {:?}", map);
    println!("Sum: {}", sum);

    // `chars` থেকে `String` তৈরি (Turbofish দিয়ে)
    let alphanumeric = "a1-b2_c3!"
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>();
    println!("Cleaned string: {}", alphanumeric);

    // Product (Factorial using range iterator)
    let fact_5: u64 = (1..=5).product();
    println!("5! = {}", fact_5);

    let (passed, failed) = split_passing_scores(&[40, 85, 55, 92, 30], 60);
    println!("Passed: {:?}, Failed: {:?}", passed, failed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collect_string_and_product() {
        let s: String = ['r', 'u', 's', 't'].into_iter().collect();
        assert_eq!(s, "rust");
        let empty_prod: u64 = std::iter::empty::<u64>().product();
        assert_eq!(empty_prod, 1); // Empty product identity = 1!
    }

    #[test]
    fn test_partition_scores() {
        let (pass, fail) = split_passing_scores(&[90, 20, 60, 59], 60);
        assert_eq!(pass, vec![90, 60]);
        assert_eq!(fail, vec![20, 59]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Duplicate Keys in `HashMap::collect`: Tuple iterator থেকে `HashMap` বা `BTreeMap`
//    collect করলে একই key পুনরায় এলে শেষের মানটি আগেরটিকে overwrite করে!
// 2. Empty `sum()` এবং `product()`: Empty iterator-এ `.sum()` দেয় `0` এবং `.product()`
//    দেয় `1` (multiplicative identity)।
// 3. `Vec::with_capacity` Optimization: `collect()` ভেতরে `size_hint()` ব্যবহার করে,
//    তাই `filter` থাকলে exact upper bound না জানায় মাঝে মাঝে reallocation হতে পারে।
