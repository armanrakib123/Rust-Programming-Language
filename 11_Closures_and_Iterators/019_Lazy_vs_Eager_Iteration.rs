//! # Lazy vs Eager Iteration (লেজি বনাম ইগার ইটারেশন ও পারফরম্যান্স)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Python-এর `list comprehension` বা JavaScript-এর `arr.map().filter()` হলো **Eager**—
//!   প্রতিটি ধাপে পুরো array-এর জন্য নতুন heap memory allocate করে ও সব element প্রসেস করে।
//! - Rust-এর `Iterator` হলো **Lazy**—কোনো intermediate `Vec` তৈরি হয় না, এবং `.find()` বা
//!   `.take()` পেলে প্রথম match-এই কাজ থামিয়ে দেয় (Short-circuiting)!
//!
//! Core Concepts:
//! - Lazy: `iter.map(...).filter(...)` নিজে কোনো কোড চালায় না (Compile-time warning:
//!   "iterators are lazy and do nothing unless consumed")!
//! - Fusion & Zero-Allocation: ১০০ কোটি সংখ্যার range `(0..1_000_000_000).map(...).find(...)`
//!   মাত্র কয়েক ন্যানোসেকেন্ড ও `O(1)` memory নেয়!
//! - কবে Eager (`collect()`) দরকার হয়? যখন ডেটা একাধিকবার ব্যবহার করতে হবে বা sort/random-access লাগবে।
//!
//! Time & Space Complexity:
//! - Lazy early-exit: `O(K)` where `K <= N` (প্রথম match পর্যন্ত), `O(1)` memory!
//! - Eager multi-pass: `O(N)` time ও `O(N)` heap space প্রতিটি ধাপে।

use std::cell::Cell;

/// কতবার predicate/transform ফাংশন কল হচ্ছে তা মেপে Lazy বনাম Eager তুলনা।
pub fn find_first_match_lazy(upper_bound: u64, target_div: u64) -> (Option<u64>, usize) {
    let eval_count = Cell::new(0usize);

    let found = (1..=upper_bound)
        .map(|x| {
            eval_count.set(eval_count.get() + 1);
            x * 3
        })
        .find(|&val| val > 50 && val % target_div == 0);

    (found, eval_count.get())
}

/// Eager (Naive) তুলনা: আগে সব element transform করে `Vec`-এ জমা করা (অকারণ allocation + work!)
pub fn find_first_match_eager(upper_bound: u64, target_div: u64) -> (Option<u64>, usize) {
    let mut eval_count = 0usize;
    let mut transformed = Vec::with_capacity(upper_bound as usize);

    for x in 1..=upper_bound {
        eval_count += 1;
        transformed.push(x * 3);
    }

    let found = transformed
        .into_iter()
        .find(|&val| val > 50 && val % target_div == 0);

    (found, eval_count)
}

fn main() {
    let n = 100_000;
    let (lazy_res, lazy_ops) = find_first_match_lazy(n, 7);
    let (eager_res, eager_ops) = find_first_match_eager(n, 7);

    println!("Lazy  -> result: {:?}, evaluations: {} (O(1) memory!)", lazy_res, lazy_ops);
    println!("Eager -> result: {:?}, evaluations: {} (allocated {} items!)", eager_res, eager_ops, n);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lazy_does_dramatically_less_work() {
        let (lazy_val, lazy_ops) = find_first_match_lazy(10_000, 7);
        let (eager_val, eager_ops) = find_first_match_eager(10_000, 7);

        assert_eq!(lazy_val, eager_val);
        assert_eq!(lazy_val, Some(63)); // 21 * 3 = 63 (> 50 এবং 7 দিয়ে বিভাজ্য)
        assert_eq!(lazy_ops, 21);
        assert_eq!(eager_ops, 10_000);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Unused Iterator Bug: `items.iter().map(|x| do_work(x));` লিখলে কিছুই ঘটবে না!
//    Rust compiler `#[must_use]` warning দেয় কারণ `Map` একটি lazy struct।
// 2. When Laziness Hurts: একটি ছোট slice-এ যদি আপনি `collect()` করে `sort` বা binary search
//    করেন বা বারবার iterate করেন, তবে একবার materialize (eager) করাই ভালো।
