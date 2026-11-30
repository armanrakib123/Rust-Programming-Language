//! # Topic: Borrow Checker Real-World Examples (বাস্তব বরো চেকার সমস্যা ও সমাধান)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - প্রায় প্রতিটি Rust ইন্টারভিউ এবং বাস্তব কোডিং-এ ৫-৬টি ক্লাসিক Borrow Checker error
//!   বারবার আসে। সেগুলোর সঠিক ও idiomatic সমাধান জানা থাকলে আপনি যেকোনো Rust কোড
//!   অনায়াসে লিখতে পারবেন।
//!
//! ## Core Concepts (ক্লাসিক Borrow Checker প্যাটার্নসমূহ):
//! 1. Entry API / Lookup-then-Insert (`HashMap` pattern)
//! 2. Mutating a Vector while inspecting it (Two-pass / Retain / Indices)
//! 3. Self-referential struct এড়ানো (Index-based Arena / `Vec` indices ব্যবহার)
//! 4. Borrowing inside `match` / `if let` (Temporary lifetimes)

use std::collections::HashMap;

/// প্যাটার্ন ১: Lookup-then-Insert সমস্যা ও `.entry()` দিয়ে সমাধান।
/// সাধারণ `if let Some(v) = map.get_mut(&k) { ... } else { map.insert(...); }` অনেক সময়
/// NLL limitation-এ (Polonius ছাড়া) compile error দেয়! `entry()`-ই সঠিক সমাধান।
pub fn count_word_frequencies<'a>(words: &[&'a str]) -> HashMap<&'a str, usize> {
    let mut counts = HashMap::new();
    for &w in words {
        // `.entry(w).or_insert(0)` একবারেই হ্যাশ লুকআপ করে এবং borrow সংঘর্ষ এড়ায়!
        *counts.entry(w).or_insert(0) += 1;
    }
    counts
}

/// প্যাটার্ন ২: Iterate করার সময় collection modify করা (Index বা `retain` প্যাটার্ন)।
/// `for x in &vec { if cond { vec.push(...); } }` কখনোই compile হবে না।
pub fn duplicate_even_numbers(nums: &mut Vec<i32>) {
    // সমাধান: মূল দৈর্ঘ্য সংরক্ষণ করে index-based লুপ চালানো
    let original_len = nums.len();
    for i in 0..original_len {
        let val = nums[i]; // এখানে immutable borrow ওই এক লাইনেই শেষ!
        if val % 2 == 0 {
            nums.push(val); // তাই এখন `push` করতে কোনো বাধা নেই!
        }
    }
}

/// প্যাটার্ন ৩: Disjoint Struct Field Borrowing — `self` মেথডের ভেতর সংঘর্ষ এড়ানো।
pub struct BufferPool {
    pub free_ids: Vec<usize>,
    pub active_count: usize,
}

impl BufferPool {
    pub fn allocate_all_free(&mut self) {
        // `self.free_ids` ও `self.active_count` ভিন্ন ফিল্ড; কিন্তু `self.helper()` কল করলে
        // পুরো `self` borrow হয়ে যেত। সরাসরি ফিল্ড অ্যাক্সেস করলে সমস্যা হয় না:
        while let Some(_id) = self.free_ids.pop() {
            self.active_count += 1;
        }
    }
}

fn main() {
    let words = ["rust", "google", "rust", "systems", "google", "rust"];
    let freq = count_word_frequencies(&words);
    println!("Word frequencies: {:?}", freq);

    let mut nums = vec![1, 2, 3, 4];
    duplicate_even_numbers(&mut nums);
    println!("After duplicating evens: {:?}", nums);

    let mut pool = BufferPool {
        free_ids: vec![101, 102, 103],
        active_count: 2,
    };
    pool.allocate_all_free();
    println!("Pool active_count: {}, free_ids: {:?}", pool.active_count, pool.free_ids);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_frequencies() {
        let f = count_word_frequencies(&["a", "b", "a"]);
        assert_eq!(f.get("a"), Some(&2));
        assert_eq!(f.get("b"), Some(&1));
    }

    #[test]
    fn test_duplicate_even_numbers() {
        let mut v = vec![1, 2, 3, 4];
        duplicate_even_numbers(&mut v);
        assert_eq!(v, vec![1, 2, 3, 4, 2, 4]);
    }

    #[test]
    fn test_buffer_pool() {
        let mut p = BufferPool { free_ids: vec![1, 2], active_count: 0 };
        p.allocate_all_free();
        assert_eq!(p.active_count, 2);
        assert!(p.free_ids.is_empty());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. "Fighting the Borrow Checker" কীভাবে জিতবেন:
//    - `HashMap`: `get_mut` + `insert` না করে `.entry()` ব্যবহার করুন।
//    - Graph/Tree: Parent-child pointer দিয়ে self-referential struct না বানিয়ে
//      `Vec<Node>` (Arena) এবং `usize` index ব্যবহার করুন — দ্রুত, cache-friendly, ও borrow-safe!
//    - Loop mutation: Iterate + push করতে চাইলে `0..len` index লুপ বা আলাদা `to_add` Vec নিন।
// 2. Temporary Lifetime in `if let`: `if let Some(x) = mutex.lock().unwrap().get(...)`
//    ব্লকের ভেতরে lock ধরে রাখে, এমনকি `else` ব্লকেও! Lock তাড়াতাড়ি ছাড়তে চাইলে আগে
//    একটি `let val = { ... };` ব্লকে মান বের করে নিন।
