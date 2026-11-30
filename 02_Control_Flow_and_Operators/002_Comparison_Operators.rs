//! # Topic: Comparison Operators (তুলনামূলক অপারেটরসমূহ)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Binary Search, Sorting, এবং Interval Merging-এর মতো অ্যালগরিদমের ভিত্তি হলো সঠিক তুলনা।
//! - Floating-point (`f64`) তুলনায় `NaN` (Not a Number) থাকলে `Eq` বা `Ord` কাজ করে না,
//!   তাই Rust-এ `f64` কেবল `PartialEq` ও `PartialOrd` ইমপ্লিমেন্ট করে।
//!
//! ## Core Concepts:
//! - Operators: `==`, `!=`, `<`, `>`, `<=`, `>=`
//! - Traits: `PartialEq`, `Eq`, `PartialOrd`, `Ord`, এবং `std::cmp::Ordering`
//! - Time Complexity: Primitive-এর জন্য O(1), String/Slice-এর জন্য O(N)

use std::cmp::Ordering;

/// দুইটি পূর্ণসংখ্যার মধ্যে সম্পর্ক `Ordering` enum-এর মাধ্যমে নির্ণয় করে।
pub fn compare_scores(alice: i32, bob: i32) -> &'static str {
    // cmp() মেথড Ordering::{Less, Equal, Greater} রিটার্ন করে
    match alice.cmp(&bob) {
        Ordering::Greater => "Alice এগিয়ে আছে",
        Ordering::Less => "Bob এগিয়ে আছে",
        Ordering::Equal => "উভয়ের স্কোর সমান",
    }
}

/// Floating-point সংখ্যাকে নিরাপদভাবে epsilon tolerance দিয়ে তুলনা করে।
/// সরাসরি `a == b` করা ফ্লোটিং পয়েন্ট এররের কারণে ভুল হতে পারে (যেমন 0.1 + 0.2 != 0.3)।
pub fn approx_equal(a: f64, b: f64, epsilon: f64) -> bool {
    if a.is_nan() || b.is_nan() {
        return false;
    }
    (a - b).abs() <= epsilon
}

/// Custom struct-এ `PartialEq` ও `PartialOrd` derive করে তুলনা করার উদাহরণ।
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

fn main() {
    let x = 42;
    let y = 100;

    println!("x == y: {}", x == y);
    println!("x != y: {}", x != y);
    println!("x < y: {}", x < y);
    println!("x >= 42: {}", x >= 42);
    println!("{}", compare_scores(85, 90));

    // Floating-point তুলনার ফাঁদ
    let sum = 0.1_f64 + 0.2_f64;
    println!("সরাসরি 0.1 + 0.2 == 0.3: {}", sum == 0.3);
    println!("Epsilon সহ তুলনা: {}", approx_equal(sum, 0.3, 1e-9));

    // NaN তুলনা সবসময় false হয় (এমনকি NaN == NaN ও false!)
    let nan = f64::NAN;
    println!("NaN == NaN: {}, NaN != NaN: {}", nan == nan, nan != nan);

    // Lexicographical comparison on Structs & Tuples
    let v1 = Version { major: 1, minor: 9, patch: 0 };
    let v2 = Version { major: 1, minor: 10, patch: 0 };
    println!("v1 < v2: {}", v1 < v2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_approx_equal() {
        assert!(approx_equal(0.1 + 0.2, 0.3, 1e-12));
        assert!(!approx_equal(f64::NAN, 0.0, 1e-9));
        assert!(!approx_equal(1.0, 1.1, 1e-5));
    }

    #[test]
    fn test_version_ordering() {
        let v_old = Version { major: 2, minor: 0, patch: 1 };
        let v_new = Version { major: 2, minor: 1, patch: 0 };
        assert!(v_old < v_new);
    }

    #[test]
    fn test_compare_scores() {
        assert_eq!(compare_scores(10, 10), "উভয়ের স্কোর সমান");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Chained Comparison নিষিদ্ধ: Python-এর মতো `1 < x < 10` Rust-এ syntax error;
//    লিখতে হবে `1 < x && x < 10`।
// 2. Float Sorting Trap: `Vec<f64>`-এ `.sort()` কল করা যায় না কারণ `f64` `Ord` নয়।
//    এর বদলে `vec.sort_by(|a, b| a.total_cmp(b))` ব্যবহার করতে হয়।
// 3. Derive Order Matters: Struct-এ `PartialOrd` derive করলে ফিল্ডগুলোর declaration order
//    অনুযায়ী lexicographical তুলনা হয়।
