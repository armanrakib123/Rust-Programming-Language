//! # Topic: Slices and Ownership (স্লাইস ও ওনারশিপ — `&[T]` এবং `&str`)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Sliding Window, Binary Search, Two Pointers, এবং Zero-Copy Parsing (যেমন HTTP/JSON parser)
//!   সবকিছুতেই **Slices** (`&[T]` এবং `&str`) ব্যবহৃত হয়, যাতে মূল array/String কপি না করেই
//!   contiguous অংশে অ্যাক্সেস করা যায়।
//! - Slice কখনো ডেটার owner নয়; এটি কেবল মূল ডেটার একটি **borrowed view (fat pointer: ptr + len)**।
//!
//! ## Core Concepts:
//! - String slice `&str` (UTF-8 valid byte boundaries-এ কাটতে হয়!)
//! - Array/Vec slice `&[T]` এবং Mutable slice `&mut [T]`
//! - Borrowing Lock: যতক্ষণ একটি slice জীবিত থাকে, ততক্ষণ মূল `Vec` বা `String` mutate করা যায় না।

/// Sliding Window Maximum Sum of size `k` — `&[i32]` slice ব্যবহার করে O(N) time, O(1) space।
pub fn max_window_sum(nums: &[i32], k: usize) -> Option<i32> {
    if k == 0 || k > nums.len() {
        return None;
    }

    // প্রথম window-এর যোগফল (slice `.windows(k)` ছাড়াই O(N) sliding)
    let mut current_sum: i32 = nums[..k].iter().sum();
    let mut max_sum = current_sum;

    for i in k..nums.len() {
        current_sum += nums[i] - nums[i - k];
        if current_sum > max_sum {
            max_sum = current_sum;
        }
    }

    Some(max_sum)
}

/// Safe UTF-8 string slicing: `str::get` ব্যবহার করলে multi-byte Unicode-এ panic হয় না!
pub fn safe_prefix_bytes(s: &str, max_bytes: usize) -> &str {
    if max_bytes >= s.len() {
        return s;
    }
    // UTF-8 char boundary খুঁজে বের করা যাতে বাংলা বা Emoji-র মাঝখানে slice না কাটে
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

fn main() {
    let mut text = String::from("Rust Engineering");
    let first: &str = &text[..4]; // "Rust"
    let second: &str = &text[5..]; // "Engineering"
    println!("Slices: '{}' | '{}'", first, second);
    // এখানে `first` ও `second` আর ব্যবহার হচ্ছে না (NLL), তাই `text` আবার mutate করা যাবে
    text.push('!');
    println!("Mutated text: {}", text);

    // UTF-8 নিরাপদ স্লাইসিং (বাংলা প্রতিটি অক্ষর UTF-8-এ সাধারণত ৩ বাইট নেয়)
    let bn = "বাংলাদেশ";
    println!("Safe 6-byte prefix of '{}': '{}'", bn, safe_prefix_bytes(bn, 6));

    // Sliding window on slice
    let data = [2, 1, 5, 1, 3, 2];
    println!("Max window sum (k=3): {:?}", max_window_sum(&data, 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_max_window_sum() {
        assert_eq!(max_window_sum(&[2, 1, 5, 1, 3, 2], 3), Some(9)); // [5, 1, 3]
        assert_eq!(max_window_sum(&[1, 2], 3), None);
        assert_eq!(max_window_sum(&[1, 2], 0), None);
    }

    #[test]
    fn test_safe_utf8_slicing() {
        let bn = "বাংলা";
        // "ব" = 3 bytes, "া" = 3 bytes -> 4 bytes চাইলে panic না হয়ে 3 bytes ("ব") দেবে
        let prefix = safe_prefix_bytes(bn, 4);
        assert_eq!(prefix, "ব");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. UTF-8 Panic Trap: `"বাংলা"[0..2]` লিখলে runtime panic হয় কারণ byte index 2 একটি
//    UTF-8 character boundary-তে পড়ে না! কখনোই arbitrary byte index দিয়ে `&str` কাটবেন না;
//    `.get()`, `.is_char_boundary()`, অথবা `.chars()` ব্যবহার করুন।
// 2. Classic Borrow Checker Quiz:
//    ```
//    let mut s = String::from("hello world");
//    let word = &s[..5];
//    s.clear(); // <-- Compile Error! কারণ `clear` `&mut self` নেয়, অথচ `word` (&str)
//               // নিচের println!-এ ব্যবহৃত হচ্ছে!
//    println!("{}", word);
//    ```
//    এই এক লাইনের উদারহণটিই প্রমাণ করে কীভাবে Rust UAF (Use-After-Free) আটকায়!
