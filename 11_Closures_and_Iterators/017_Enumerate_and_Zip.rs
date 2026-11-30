//! # `enumerate`, `zip`, এবং `windows` (সূচক, পেয়ারিং ও স্লাইডিং উইন্ডো)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Competitive Programming ও Coding Interview-এ (যেমন LeetCode/Google-এ Two-Sum,
//!   Dot Product, Monotonic Check, Sliding Window) `enumerate()`, `zip()`, এবং `windows()`
//!   ব্যবহার করলে index arithmetic ভুল (`i + 1` out-of-bounds panic) পুরোপুরি দূর হয়!
//!
//! Core Concepts:
//! - `.enumerate()` -> প্রতিটি item-এর সাথে `(index, item)` দেয় (`0`-based `usize`)।
//! - `.zip(other)` -> দুটি iterator-কে pair করে `(a, b)` দেয়; **ছোটটির দৈর্ঘ্য** শেষ হলেই থেমে যায়!
//! - `.windows(k)` (slice method) -> contiguous overlapping slices `&[T]` দেয় (bounds-safe!)।
//!
//! Time & Space Complexity:
//! - `O(N)` time, `O(1)` extra space (কোনো allocation নেই)।

/// Dot Product: দুটি vector-এর সমান্তরাল গুণফলের যোগফল (`zip` ব্যবহার করে zero bounds-check!)
pub fn dot_product(a: &[i64], b: &[i64]) -> i64 {
    a.iter().zip(b.iter()).map(|(&x, &y)| x * y).sum()
}

/// `windows(2)` ব্যবহার করে যাচাই করা array-টি strictly increasing কি না
pub fn is_strictly_increasing(nums: &[i32]) -> bool {
    nums.windows(2).all(|w| w[0] < w[1])
}

/// `enumerate` ব্যবহার করে প্রথমবার কোনো condition পূরণ হওয়া index ও value খুঁজে বের করা
pub fn find_first_spike(latencies: &[u64], limit: u64) -> Option<(usize, u64)> {
    latencies
        .iter()
        .copied()
        .enumerate()
        .find(|&(_idx, val)| val > limit)
}

fn main() {
    let v1 = [1, 2, 3];
    let v2 = [4, 5, 6, 999]; // `zip` এখানে 4th element `999` নিরাপদে উপেক্ষা করবে!
    println!("Dot product: {}", dot_product(&v1, &v2));

    println!("Is [1, 3, 5, 9] strictly increasing? {}", is_strictly_increasing(&[1, 3, 5, 9]));
    println!("Is [1, 3, 3, 9] strictly increasing? {}", is_strictly_increasing(&[1, 3, 3, 9]));

    let latencies = [12, 18, 150, 22, 300];
    println!("First spike > 100ms: {:?}", find_first_spike(&latencies, 100));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zip_unequal_lengths() {
        assert_eq!(dot_product(&[2, 3], &[4, 5, 100]), 23);
        assert_eq!(dot_product(&[], &[1, 2]), 0);
    }

    #[test]
    fn test_windows_edge_cases() {
        // 0 বা 1 element থাকলে কোনো 2-element window নেই -> trivially true
        assert!(is_strictly_increasing(&[]));
        assert!(is_strictly_increasing(&[42]));
        assert!(!is_strictly_increasing(&[5, 5]));
    }

    #[test]
    fn test_enumerate_find() {
        assert_eq!(find_first_spike(&[10, 200, 300], 100), Some((1, 200)));
        assert_eq!(find_first_spike(&[10, 20], 100), None);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `zip` Silent Truncation: দুটি slice-এর দৈর্ঘ্য সমান হওয়া বাধ্যতামূলক হলে আগে
//    `assert_eq!(a.len(), b.len())` বা `itertools::zip_eq`-এর মতো check করুন, নতুবা `zip`
//    বাড়তি অংশ নীরবে বাদ দেবে।
// 2. `enumerate().skip(k)` vs `skip(k).enumerate()`: Order সাবধান!
//    `iter.enumerate().skip(2)` মূল index (`2, 3, ...`) রাখে, আর `iter.skip(2).enumerate()`
//    index `0` থেকে শুরু করে!
