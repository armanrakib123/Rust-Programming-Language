//! # `Result<T, E>` Type - পুনরুদ্ধারযোগ্য ত্রুটির ভিত্তি
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! Java বা Python-এর মতো Exception throwing মেকানিজম Rust-এ নেই। এর পরিবর্তে Rust
//! `Result<T, E>` enum ব্যবহার করে। এতে ফাংশনের টাইপ সিগনেচার দেখেই বোঝা যায় কী ধরনের
//! ত্রুটি হতে পারে, এবং কম্পাইলার বাধ্য করে ত্রুটি হ্যান্ডেল করতে (`#[must_use]`)।
//! এটি **Zero-cost Abstraction**—কোনো হিডেন স্ট্যাক আনওয়াইন্ডিং ওভারহেড ছাড়াই হ্যাপিয়েস্ট ও এরর পাথ আলাদা করে।
//!
//! ## Core Concepts:
//! ```rust
//! enum Result<T, E> {
//!     Ok(T),   // অপারেশন সফল, T মান বহন করে
//!     Err(E),  // অপারেশন ব্যর্থ, E ত্রুটি বহন করে
//! }
//! ```
//! - **Combinators**: `map`, `map_err`, `and_then`, `or_else`, `unwrap_or` ব্যবহার করে
//!   ক্লিন ফাংশনাল পাইপলাইন তৈরি করা যায়।

use std::num::ParseIntError;

/// দুটি পূর্ণসংখ্যা ভাগ করার ফাংশন যা শূন্য দিয়ে ভাগ করলে প্যানিক না করে `Result` ফেরত দেয়।
/// Time Complexity: O(1), Space Complexity: O(1) (Stack allocated)
fn safe_divide(numerator: i64, denominator: i64) -> Result<i64, String> {
    if denominator == 0 {
        Err(String::from("শূন্য (0) দিয়ে ভাগ করা সম্ভব নয়"))
    } else {
        Ok(numerator / denominator)
    }
}

/// স্ট্রিং থেকে পজিটিভ ইউজার আইডি পার্স করা।
/// এখানে `Result`-এর `and_then` ও `map_err` কম্বিনেটর ব্যবহার দেখানো হয়েছে।
fn parse_positive_user_id(input: &str) -> Result<u64, String> {
    // ১. প্রথমে স্ট্রিং থেকে i64 পার্স করি; ParseIntError কে String-এ রূপান্তর করি
    let parsed: i64 = input
        .trim()
        .parse::<i64>()
        .map_err(|e: ParseIntError| format!("অবৈধ সংখ্যা '{}': {}", input, e))?;

    // ২. ডোমেইন ভ্যালিডেশন: ইউজার আইডি অবশ্যই ধনাত্মক হতে হবে
    if parsed <= 0 {
        return Err(format!("ইউজার আইডি অবশ্যই > 0 হতে হবে, পাওয়া গেছে: {}", parsed));
    }

    Ok(parsed as u64)
}

/// `and_then` ও `map` দিয়ে একাধিক `Result` অপারেশন চেইন করা।
fn compute_user_shard(raw_id: &str, total_shards: i64) -> Result<i64, String> {
    parse_positive_user_id(raw_id)
        .map(|id| id as i64)
        .and_then(|id| safe_divide(id, total_shards))
        .map(|quotient| quotient % 10)
}

fn main() {
    println!("=== Result<T, E> ডেমো ===");

    // ১. মৌলিক match ব্যবহার
    match safe_divide(42, 6) {
        Ok(val) => println!("42 / 6 = {}", val),
        Err(err) => println!("ত্রুটি: {}", err),
    }

    match safe_divide(42, 0) {
        Ok(val) => println!("ফলাফল: {}", val),
        Err(err) => println!("প্রত্যাশিত ত্রুটি ধরা পড়েছে: {}", err),
    }

    // ২. Combinators চেইন পরীক্ষা
    let inputs = ["  1050  ", "-5", "abc", "0"];
    for raw in inputs {
        match compute_user_shard(raw, 10) {
            Ok(shard) => println!("ইনপুট '{}' => Shard Bucket: {}", raw, shard),
            Err(e) => println!("ইনপুট '{}' => ব্যর্থ: {}", raw, e),
        }
    }

    // ৩. ফলব্যাক মান প্রদান (`unwrap_or_else`)
    let fallback_val = safe_divide(10, 0).unwrap_or_else(|err| {
        println!("লগ: {}, ডিফল্ট 0 ব্যবহার করা হচ্ছে", err);
        0
    });
    println!("ফলব্যাক মান: {}", fallback_val);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_divide() {
        assert_eq!(safe_divide(20, 4), Ok(5));
        assert!(safe_divide(20, 0).is_err());
    }

    #[test]
    fn test_parse_positive_user_id() {
        assert_eq!(parse_positive_user_id(" 99 "), Ok(99));
        assert!(parse_positive_user_id("0").is_err());
        assert!(parse_positive_user_id("-12").is_err());
        assert!(parse_positive_user_id("not_a_num").is_err());
    }

    #[test]
    fn test_compute_user_shard() {
        assert_eq!(compute_user_shard("123", 10), Ok(2));
        assert!(compute_user_shard("123", 0).is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. `Result` টাইপে `#[must_use]` অ্যাট্রিবিউট থাকে; তাই রিটার্ন ভ্যালু ইগনোর করলে কম্পাইলার ওয়ার্নিং দেয়।
// ২. `unwrap_or(expensive_fn())` লেখার সময় সতর্ক থাকুন—`expensive_fn()` সবসময় ইভ্যালুয়েট হয়,
//    এমনকি `Ok` হলেও! এর বদলে সবসময় `unwrap_or_else(|_| expensive_fn())` (lazy evaluation) ব্যবহার করুন।
// ৩. `Result<T, E>`-এর সাইজ হলো `max(size_of::<T>(), size_of::<E>()) + discriminant` (Stack-এ থাকে)।
//    `E` অনেক বড় স্ট্রাক্ট হলে `Box<E>` ব্যবহার করে `Ok` পাথের মেমরি কপি কমানো যায় (Performance Optimization)।
