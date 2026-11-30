//! # `fold`, `try_fold`, এবং `reduce` (অ্যাকুমুলেশন ও স্টেটফুল অ্যাগ্রিগেশন)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - একটি sequence-কে একক সারসংক্ষেপে (যেমন running balance, histogram, min/max pair,
//!   বা error-prone computation) পরিণত করার জন্য `fold` এবং `reduce` অপরিহার্য।
//! - `try_fold` হলো Rust-এর **short-circuiting** fold—কোনো ধাপে `Err` বা `None` পেলেই
//!   সাথে সাথে বাকি iteration বন্ধ করে দেয়! (ভেতরে `find`, `all`, `any` সবই `try_fold` দিয়ে তৈরি!)
//!
//! Core Concepts:
//! - `fold(init, |acc, item| ...)`: একটি initial value নেয়; empty iterator-এও `init` রিটার্ন করে।
//!   Accumulator-এর type (`B`) iterator-এর item type (`A`) থেকে ভিন্ন হতে পারে!
//! - `reduce(|acc, item| ...)`: কোনো initial value নেয় না—প্রথম item-ই initial accumulator হয়
//!   এবং `Option<Item>` রিটার্ন করে (empty হলে `None`)।
//! - `try_fold(init, |acc, item| -> Result/Option)`: Error বা overflow পেলেই early return!
//!
//! Time & Space Complexity:
//! - `O(N)` time, `O(1)` extra stack space (বা accumulator-এর সাইজ)।

use std::collections::HashMap;

/// `fold` ব্যবহার করে একক পাসে Frequency Map (Histogram) তৈরি
/// লক্ষ্য করুন: Item হলো `&str`, কিন্তু Accumulator হলো `HashMap<&str, usize>`!
pub fn word_frequency<'a>(words: &[&'a str]) -> HashMap<&'a str, usize> {
    words.iter().fold(HashMap::new(), |mut counts, &word| {
        *counts.entry(word).or_insert(0) += 1;
        counts
    })
}

/// `reduce` ব্যবহার করে Custom Score-এর সর্বোচ্চ উপাদান খুঁজে বের করা
pub fn find_max_by_abs(nums: &[i32]) -> Option<i32> {
    nums.iter()
        .copied()
        .reduce(|best, x| if x.abs() > best.abs() { x } else { best })
}

/// `try_fold` ব্যবহার করে Overflow-safe Running Sum:
/// Overflow হওয়া মাত্রই বাকি elements না দেখেই `None` রিটার্ন করবে!
pub fn checked_sum_u8(bytes: &[u8]) -> Option<u8> {
    bytes.iter().try_fold(0u8, |acc, &b| acc.checked_add(b))
}

fn main() {
    let logs = ["GET", "POST", "GET", "DELETE", "GET", "POST"];
    println!("Method frequencies: {:?}", word_frequency(&logs));

    println!("Max by abs in [-50, 12, 30]: {:?}", find_max_by_abs(&[-50, 12, 30]));
    println!("Max by abs in []: {:?}", find_max_by_abs(&[]));

    println!("Checked sum [100, 100, 50]: {:?}", checked_sum_u8(&[100, 100, 50]));
    println!("Checked sum [200, 100, 1]: {:?}", checked_sum_u8(&[200, 100, 1]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fold_histogram() {
        let freq = word_frequency(&["a", "b", "a"]);
        assert_eq!(freq.get("a"), Some(&2));
        assert_eq!(freq.get("b"), Some(&1));
        assert!(word_frequency(&[]).is_empty());
    }

    #[test]
    fn test_reduce_empty_and_non_empty() {
        assert_eq!(find_max_by_abs(&[]), None);
        assert_eq!(find_max_by_abs(&[-10, 5, -2]), Some(-10));
    }

    #[test]
    fn test_try_fold_overflow_short_circuit() {
        assert_eq!(checked_sum_u8(&[100, 155]), Some(255));
        assert_eq!(checked_sum_u8(&[100, 156, 1]), None);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `fold` vs `reduce`: যদি empty input-এর জন্য একটি স্বাভাবিক default থাকে (যেমন sum = 0,
//    বা নতুন `HashMap`), তবে `fold` ব্যবহার করুন। আর যদি `min`/`max`-এর মতো empty হলে
//    `None` হওয়া উচিত হয়, তবে `reduce` ব্যবহার করুন!
// 2. Ownership in `fold`: যদি accumulator একটি বড় `Vec` বা `HashMap` হয়, তবে `|mut acc, x|`
//    লিখে সেই `acc` রিটার্ন করলে প্রতিবার move হয় (O(1) pointer move, কোনো copy নয়)।
