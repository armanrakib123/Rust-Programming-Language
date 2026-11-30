//! # 007: Interior Mutability Pattern (অভ্যন্তরীণ পরিবর্তনশীলতা)
//!
//! Interior Mutability হলো এমন একটি ডিজাইন প্যাটার্ন যা বাইরের দিক থেকে immutable reference (`&T`)
//! গ্রহণ করেও ভেতরের ডেটা পরিবর্তন (mutate) করার অনুমতি দেয়—তাও Rust-এর Memory Safety বজায় রেখে।
//! এর মূলে রয়েছে `UnsafeCell<T>`, যা Rust-এ shared reference থেকে mutation-এর একমাত্র বৈধ পথ।
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - Lazy initialization / Memoization / Caching (যেমন: GraphQL resolver বা DP memo table)।
//! - Observer pattern ও Reference-counted mutable state।
//! - Compiler optimization (noalias guarantee) কীভাবে `UnsafeCell` দ্বারা নিয়ন্ত্রিত হয় তা জানা।
//!
//! ## Complexity:
//! - Memoized Fibonacci: O(n) time (naive recursion-এ O(2^n)), O(n) space।

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

/// একটি Memoization Cache, যা `&self` মেথডের ভেতরে রেজাল্ট ক্যাশ করে।
struct FibCalculator {
    cache: RefCell<HashMap<u32, u64>>,
    cache_hits: Cell<usize>, // Copy টাইপের জন্য `Cell` `RefCell`-এর চেয়ে দ্রুত ও panic-free
}

impl FibCalculator {
    fn new() -> Self {
        Self {
            cache: RefCell::new(HashMap::new()),
            cache_hits: Cell::new(0),
        }
    }

    /// `&self` নেয়, তবুও ভেতরের `cache` এবং `cache_hits` আপডেট করে!
    fn fib(&self, n: u32) -> u64 {
        if n <= 1 {
            return n as u64;
        }

        // সতর্কতা: `if let Some(&val) = self.cache.borrow().get(&n)` লিখলে
        // ম্যাচিং চলাকালীন borrow ধরে থাকবে না কারণ এখানে `u64` (Copy) রিটার্ন হচ্ছে।
        if let Some(&cached) = self.cache.borrow().get(&n) {
            self.cache_hits.set(self.cache_hits.get() + 1);
            return cached;
        }

        // রিকার্সিভ কলের সময় কোনো RefMut ধরে রাখা হয়নি—তাই panic হবে না!
        let result = self.fib(n - 1) + self.fib(n - 2);
        self.cache.borrow_mut().insert(n, result);
        result
    }

    fn hits(&self) -> usize {
        self.cache_hits.get()
    }
}

fn main() {
    let calc = FibCalculator::new(); // লক্ষ করুন: `mut` নেই!
    let f40 = calc.fib(40);
    println!("fib(40) = {}, cache hits = {}", f40, calc.hits());

    // Cell<T> বনাম RefCell<T> ছোট উদাহরণ
    let counter = Cell::new(0);
    counter.set(counter.get() + 1);
    println!("Cell counter: {}", counter.get());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_memoized_fibonacci() {
        let calc = FibCalculator::new();
        assert_eq!(calc.fib(0), 0);
        assert_eq!(calc.fib(1), 1);
        assert_eq!(calc.fib(10), 55);
        assert_eq!(calc.fib(40), 102_334_155);
        assert!(calc.hits() > 0);
    }

    #[test]
    fn test_repeated_call_hits_cache() {
        let calc = FibCalculator::new();
        let _ = calc.fib(20);
        let hits_before = calc.hits();
        let _ = calc.fib(20);
        assert_eq!(calc.hits(), hits_before + 1);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. `UnsafeCell<T>` ছাড়া raw pointer দিয়ে `&T` কে `&mut T`-তে cast করা Undefined Behavior (UB)!
//    কারণ LLVM `&T`-কে immutable ধরে নিয়ে aggressive optimization করে; `UnsafeCell` কম্পাইলারকে তা না করতে বলে।
// ২. রিকার্সিভ ফাংশনে `RefCell::borrow_mut()` ধরে রেখে রিকার্সিভ কল করলে নিশ্চিত BorrowMutError panic হবে।
// ৩. `std::cell::OnceCell` (Rust 1.70+) ও `LazyCell` (Rust 1.80+) এককালীন lazy initialization-এর জন্য দারুণ।
