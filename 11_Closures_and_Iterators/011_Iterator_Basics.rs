//! # Iterator Basics (ইটারেটর বেসিকস ও `next()` মেকানিক্স)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এ raw index loop (`for i in 0..vec.len()`) এর তুলনায় Iterator ব্যবহার করলে
//!   bounds checking দূর হয় (CPU pipeline দ্রুত কাজ করে, অফ-বাই-ওয়ান বাগ অসম্ভব হয়ে পড়ে)।
//! - Streams, Cursors, এবং Sliding Windows প্রসেসিংয়ে Iterator হলো মূল ভিত্তি।
//!
//! Core Concepts:
//! - `Iterator` মূলত একটি state machine যার একটিই core method: `fn next(&mut self) -> Option<Self::Item>`।
//! - প্রতিটি `.next()` কল iterator-এর internal state এগিয়ে দেয় (তাই mutable `mut iter` লাগে)।
//! - `for x in vec.iter()` লুপ আসলে compiler ভেতরে `loop { match iter.next() { Some(x) => ..., None => break } }`-এ
//!   desugar করে!
//!
//! Time & Space Complexity:
//! - `O(1)` per `.next()` step; কোনো extra heap memory লাগে না।

/// ম্যানুয়ালি `next()` চালিয়ে এবং `while let Some(...)` ব্যবহার করে stream parsing-এর উদাহরণ।
/// উদাহরণ: Command-line arguments বা key-value tokens পার্স করা।
pub fn parse_flag_value(args: &[&str], target_flag: &str) -> Option<String> {
    let mut iter = args.iter();
    while let Some(&token) = iter.next() {
        if token == target_flag {
            // পরের টোকেনটি নিতে সরাসরি আবার `iter.next()` কল করা যাচ্ছে!
            return iter.next().map(|&val| val.to_string());
        }
    }
    None
}

fn main() {
    let numbers = vec![10, 20, 30];
    // `iter` অবশ্যই `mut` হতে হবে কারণ `.next()` অভ্যন্তরীণ cursor পরিবর্তন করে
    let mut iter = numbers.iter();

    println!("1st: {:?}", iter.next()); // Some(&10)
    println!("2nd: {:?}", iter.next()); // Some(&20)
    println!("3rd: {:?}", iter.next()); // Some(&30)
    println!("4th: {:?}", iter.next()); // None (Exhausted)

    // Real-world flag parsing demo
    let cli_args = ["--port", "8080", "--env", "prod"];
    println!("Parsed --env: {:?}", parse_flag_value(&cli_args, "--env"));
    println!("Parsed --missing: {:?}", parse_flag_value(&cli_args, "--missing"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_manual_next_exhaustion() {
        let data = [1, 2];
        let mut it = data.iter();
        assert_eq!(it.next(), Some(&1));
        assert_eq!(it.next(), Some(&2));
        assert_eq!(it.next(), None);
        assert_eq!(it.next(), None); // পরবর্তীতেও None থাকে
    }

    #[test]
    fn test_parse_flag_value_edge_cases() {
        assert_eq!(
            parse_flag_value(&["--host", "localhost"], "--host"),
            Some(String::from("localhost"))
        );
        // Flag একদম শেষে থাকলে পরের value নেই -> None
        assert_eq!(parse_flag_value(&["--host"], "--host"), None);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Bounds Check Elimination (BCE): `for i in 0..arr.len() { arr[i] }` প্রতিবার runtime-এ
//    bounds check করতে পারে, কিন্তু `for &x in arr.iter()` এ Rust slice iterator raw pointer
//    ব্যবহার করে যা নিরাপদ ও সাধারণত bounds-check-free!
// 2. Consuming vs Borrowing: `iter` exhausted হলে পুনরায় ব্যবহার করা যায় না; নতুন করে `.iter()`
//    কল করতে হয়।
