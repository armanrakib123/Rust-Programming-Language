//! # Unit Test Basics in Rust
//! 
//! এই মডিউলে আমরা Rust-এর বিল্ট-ইন Unit Testing ফ্রেমওয়ার্কের মৌলিক ধারণা নিয়ে আলোচনা করব।
//! FAANG ইন্টারভিউ এবং প্রোডাকশন সফটওয়্যার ইঞ্জিনিয়ারিং-এ কোডের কারেক্টনেস (Correctness) নিশ্চিত করার জন্য
//! Unit Testing অত্যন্ত গুরুত্বপূর্ণ।
//!
//! ## Core Concepts:
//! 1. **`#[test]` attribute**: কোনো ফাংশনকে টেস্ট হিসেবে চিহ্নিত করতে এটি ব্যবহার করা হয়।
//! 2. **`assert!`, `assert_eq!`, `assert_ne!`**: কন্ডিশন যাচাই করার জন্য বিল্ট-ইন ম্যাক্রো।
//! 3. **Test Module**: সাধারণত `mod tests` তৈরি করে `#[cfg(test)]` এট্রিবিউট দিয়ে টেস্ট কোড আলাদা রাখা হয়।
//!
//! ## Cargo Commands:
//! - `cargo test`: সমস্ত টেস্ট রান করার জন্য।
//! - `cargo test test_name`: নির্দিষ্ট কোনো টেস্ট রান করার জন্য।
//! - `cargo test -- --nocapture`: `println!` আউটপুট কনসোলে দেখানোর জন্য।

/// দুটি সংখ্যার যোগফল নির্ণয় করে।
/// 
/// # Examples
/// ```
/// let result = add(2, 3);
/// assert_eq!(result, 5);
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    // এখানে সাধারণ যোগ করা হচ্ছে
    a + b
}

/// একটি স্ট্রিং রিভার্স করে।
pub fn reverse_string(s: &str) -> String {
    // UTF-8 সেফটি বজায় রেখে স্ট্রিং রিভার্স করা
    s.chars().rev().collect()
}

fn main() {
    println!("=== Unit Test Basics Demo ===");
    let sum = add(10, 20);
    println!("10 + 20 = {}", sum);

    let reversed = reverse_string("FAANG");
    println!("Reversed 'FAANG' = {}", reversed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_positive() {
        // দুটি পজিটিভ সংখ্যার যোগফল পরীক্ষা
        let result = add(5, 5);
        assert_eq!(result, 10, "5 + 5 should be 10");
    }

    #[test]
    fn test_add_negative() {
        // নেগেটিভ সংখ্যার ক্ষেত্রে যোগফল পরীক্ষা
        let result = add(-2, -3);
        assert_eq!(result, -5);
    }

    #[test]
    fn test_reverse_string() {
        // স্ট্রিং রিভার্সাল টেস্ট
        let original = "rust";
        let res = reverse_string(original);
        assert_eq!(res, "tsur");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. **Test Isolation**: প্রতিটি টেস্ট ইন্ডিপেন্ডেন্ট হতে হবে যাতে একটির স্টেট অন্যটিকে প্রভাবিত না করে।
// 2. **Naming Convention**: টেস্ট ফাংশনের নাম এমন হওয়া উচিত যা দেখলেই বোঝা যায় কী টেস্ট করা হচ্ছে (যেমন: `test_add_with_overflow_returns_error`)।
// 3. **Edge Cases**: শূন্য (zero), ওভারফ্লো (overflow), এবং নাল বা এম্পটি কেসগুলো সবসময় টেস্টে অন্তর্ভুক্ত করুন।
