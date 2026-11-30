//! # Closure Basics (ক্লোজার বেসিকস ও অ্যানোনিমাস ফাংশন)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এর ক্লোজার শুধু anonymous function নয়—এটি আশেপাশের environment (local variables)
//!   capture করতে পারে এবং compile-time-এ একটি unique, unnamed struct তৈরি করে (Zero-cost abstraction)।
//! - Sorting comparators, thread spawning, retry callbacks, এবং iterator pipelines-এ ক্লোজার অপরিহার্য।
//!
//! Core Concepts:
//! - সাধারণ `fn` item পরিবেশের ভেরিয়েবল capture করতে পারে না, কিন্তু ক্লোজার (`|args| body`) পারে।
//! - প্রতিটি ক্লোজারের নিজস্ব অদ্বিতীয় (unnameable) type থাকে—দুটি দেখতে হুবহু একরকম ক্লোজারের
//!   type-ও আলাদা!
//! - কোনো ক্লোজার যদি কোনো ভেরিয়েবল capture না করে, তবে সেটি function pointer `fn(...) -> ...`-এ
//!   coerce হতে পারে।
//!
//! Time & Space Complexity:
//! - Zero-overhead static dispatch (`inline` হয়ে যায়); capture না করলে struct size = 0 bytes (ZST)।

/// একটি ফাংশন যা `fn(i32) -> i32` নেয় (কোনো capture ছাড়া ক্লোজারও এখানে pass করা যায়!)
pub fn apply_fn_pointer(x: i32, f: fn(i32) -> i32) -> i32 {
    f(x)
}

/// Generic ফাংশন যা যেকোনো ক্লোজার বা ফাংশন নিতে পারে (`Fn` trait ব্যবহার করে)
pub fn apply_with_threshold<F>(values: &[i32], predicate: F) -> Vec<i32>
where
    F: Fn(i32) -> bool,
{
    let mut out = Vec::new();
    for &v in values {
        if predicate(v) {
            out.push(v);
        }
    }
    out
}

fn main() {
    // ১. সাধারণ ক্লোজার (কোনো environment capture নেই)
    let square = |x: i32| -> i32 { x * x };
    println!("square(5) = {}", square(5));

    // যেহেতু `square` কিছু capture করেনি, এটি `fn(i32) -> i32`-তে coerce হতে পারে
    println!("via fn pointer: {}", apply_fn_pointer(6, square));

    // ২. Environment-capturing ক্লোজার
    let min_latency_ms = 50;
    // এখানে `is_slow` ক্লোজারটি বাইরের `min_latency_ms` ভেরিয়েবলটিকে capture করেছে
    let is_slow = |latency| latency >= min_latency_ms;

    let samples = [12, 50, 88, 30, 120];
    let slow_samples = apply_with_threshold(&samples, is_slow);
    println!("Slow latencies (>= {}ms): {:?}", min_latency_ms, slow_samples);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_non_capturing_closure_as_fn_pointer() {
        let double = |n: i32| n * 2;
        assert_eq!(apply_fn_pointer(7, double), 14);
    }

    #[test]
    fn test_capturing_closure_filtering() {
        let limit = 10;
        let result = apply_with_threshold(&[5, 10, 15, 0], |x| x > limit);
        assert_eq!(result, vec![15]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Unique Closure Type Pitfall:
//    `let mut f = |x| x + 1; f = |x| x + 2;` -> এটি Compile Error দেবে! কারণ দুটি ক্লোজারের
//    type আলাদা, যদিও signature একই। এক্ষেত্রে `fn(i32) -> i32` বা `Box<dyn Fn(i32) -> i32>` লাগবে।
// 2. Under the Hood: Compiler প্রতিটি ক্লোজারের জন্য একটি hidden struct তৈরি করে, যেখানে
//    captured variable-গুলো field হিসেবে থাকে এবং `FnOnce`/`FnMut`/`Fn` implement হয়।
