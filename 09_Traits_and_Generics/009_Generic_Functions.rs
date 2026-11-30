//! # Generic Functions - টাইপ-প্যারামেটারাইজড অ্যালগরিদম ও Monomorphization
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! Generic Functions ব্যবহার করে আমরা একবার একটি অ্যালগরিদম (যেমন Binary Search, Merge,
//! বা Rate Limiter helper) লিখি যা `i32`, `f64`, `String`, বা কাস্টম স্ট্রাক্ট—সবকিছুর জন্য কাজ করে।
//! Rust কম্পাইলার **Monomorphization** প্রক্রিয়ায় কম্পাইল টাইমে প্রতিটি ব্যবহৃত কংক্রিট
//! টাইপের জন্য আলাদা মেশিন কোড তৈরি করে—ফলে **Zero Runtime Overhead** (Java Generics-এর মতো
//! boxing/type-erasure বা Python-এর মতো dynamic lookup নেই)!
//!
//! ## Core Concepts:
//! 1. **Monomorphization**: `fn largest<T>(...)` যদি `i32` এবং `f64`-এর জন্য কল হয়, তবে কম্পাইলার
//!    `largest_i32` ও `largest_f64` নামে দুটি অপ্টিমাইজড ফাংশন জেনারেট করে।
//! 2. **Trade-off**: Runtime speed সর্বোচ্চ (inlining সম্ভব), কিন্তু অনেক বেশি জেনেরিক ইনস্ট্যান্স
//!    থাকলে **Compile Time ও Binary Size (Code Bloat)** বাড়তে পারে।
//! 3. **Const Generics (`const N: usize`)**: মান-ভিত্তিক জেনেরিক্স (যেমন ফিক্সড-সাইজ অ্যারে `[T; N]`)!

use std::cmp::Ordering;

/// জেনেরিক বাইনারি সার্চ: যেকোনো `Ord` স্লাইসে কাজ করে।
/// Time Complexity: O(log N), Space Complexity: O(1)
fn binary_search_generic<T: Ord>(slice: &[T], target: &T) -> Option<usize> {
    let mut left = 0;
    let mut right = slice.len();

    while left < right {
        let mid = left + (right - left) / 2; // Overflow-safe midpoint
        match slice[mid].cmp(target) {
            Ordering::Equal => return Some(mid),
            Ordering::Less => left = mid + 1,
            Ordering::Greater => right = mid,
        }
    }
    None
}

/// একাধিক জেনেরিক প্যারামিটার ও কনভার্সন ফাংশন।
/// `Copy` বাউন্ড ছাড়া রেফারেন্স `&[T]` রিটার্ন করে, ফলে বড় স্ট্রাক্টেও মেমরি কপি হয় না!
fn find_min_ref<T: PartialOrd>(items: &[T]) -> Option<&T> {
    let mut min_item = items.first()?;
    for item in items.iter().skip(1) {
        if item < min_item {
            min_item = item;
        }
    }
    Some(min_item)
}

/// Const Generics (`const N: usize`): স্ট্যাক-অ্যালোকেটেড ফিক্সড-সাইজ অ্যারের ডট প্রোডাক্ট!
/// কম্পাইল টাইমেই নিশ্চিত হয় যে দুটি ভেক্টরের ডাইমেনশন `N` সমান (কোনো রানটাইম দৈর্ঘ্য চেক লাগে না)।
fn dot_product<T, const N: usize>(a: &[T; N], b: &[T; N]) -> T
where
    T: Copy + Default + std::ops::Add<Output = T> + std::ops::Mul<Output = T>,
{
    let mut acc = T::default();
    for i in 0..N {
        acc = acc + (a[i] * b[i]);
    }
    acc
}

fn main() {
    println!("=== Generic Functions & Const Generics ডেমো ===");

    // ১. বাইনারি সার্চ i32 এবং &str উভয়ের ওপর (Monomorphization)
    let nums = [2, 5, 8, 12, 16, 23, 38, 56];
    println!("23 এর ইনডেক্স: {:?}", binary_search_generic(&nums, &23));

    let names = ["alice", "bob", "charlie", "david"];
    println!("'charlie' এর ইনডেক্স: {:?}", binary_search_generic(&names, &"charlie"));

    // ২. Zero-copy reference return
    let words = [String::from("zebra"), String::from("alpha"), String::from("mango")];
    println!("সর্বনিম্ন শব্দ (রেফারেন্স): {:?}", find_min_ref(&words));

    // ৩. Const Generics ডট প্রোডাক্ট (Stack-only, compile-time dimension check)
    let v1 = [1.0_f64, 2.0, 3.0];
    let v2 = [4.0_f64, 5.0, 6.0];
    println!("3D ডট প্রোডাক্ট: {}", dot_product(&v1, &v2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_binary_search_generic() {
        assert_eq!(binary_search_generic(&[1, 3, 5, 7], &5), Some(2));
        assert_eq!(binary_search_generic(&[1, 3, 5, 7], &4), None);
        assert_eq!(binary_search_generic::<i32>(&[], &1), None);
    }

    #[test]
    fn test_dot_product_const_generics() {
        assert_eq!(dot_product(&[1, 2, 3], &[4, 5, 6]), 32);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. **Code Bloat Mitigation (Polymorphization / Outline Pattern)**: যদি একটি বিশাল জেনেরিক ফাংশন
//    অনেক টাইপের জন্য ব্যবহার হয়, তবে টাইপ-স্বাধীন (non-generic) অংশটি একটি ভেতরের নন-জেনেরিক
//    হেল্পার ফাংশনে সরিয়ে দিন (যেমন `fn inner(bytes: &[u8])`)। এতে বাইনারি সাইজ ও কম্পাইল টাইম কমে!
//    `std::fs::read<P: AsRef<Path>>(path: P)` ঠিক এই টেকনিক ব্যবহার করে (`inner(path.as_ref())`)।
// ২. স্ট্রিং বা বড় স্ট্রাক্টে `T: Clone` চাওয়ার চেয়ে `&[T]` নিয়ে `Option<&T>` রিটার্ন করা অনেক বেশি দক্ষ।
