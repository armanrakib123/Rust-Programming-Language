//! # Topic: References & Dereferencing (রেফারেন্স, ডিরেফারেন্সিং ও Fat Pointers)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - C/C++-এর raw pointer (`*T`)-এর সাথে Rust-এর reference (`&T`, `&mut T`)-এর মূল পার্থক্য
//!   হলো: Rust reference **কখনোই null বা dangling হতে পারে না** এবং সবসময় aligned থাকে।
//! - Thin pointer (`&i32` = 8 bytes) বনাম Fat pointer (`&str`, `&[i32]`, `&dyn Trait` = 16 bytes)
//!   জানা Systems Programming ইন্টারভিউতে খুবই গুরুত্বপূর্ণ।
//!
//! ## Core Concepts:
//! - Referencing (`&x`) ও Dereferencing (`*r`)
//! - Pointer Comparison (`std::ptr::eq`) বনাম Value Comparison (`==`)
//! - Thin vs Fat Pointer sizes

use std::mem::size_of;
use std::ptr;

/// দুইটি reference একই memory address-এ পয়েন্ট করছে নাকি শুধু মান সমান তা যাচাই করে।
pub fn compare_value_vs_identity(a: &i32, b: &i32) -> (bool, bool) {
    let same_value = a == b;      // মানের তুলনা (auto-deref)
    let same_address = ptr::eq(a, b); // মেমরি ঠিকানার তুলনা
    (same_value, same_address)
}

/// Nested reference ও explicit dereference উদাহরণ।
pub fn sum_nested_refs(a: &&i32, b: &i32) -> i32 {
    // `a` হলো `&&i32`, তাই দুইবার deref (`**a`) অথবা match/method লাগে
    **a + *b
}

fn main() {
    let x = 100;
    let y = 100;
    let r1 = &x;
    let r2 = &x;
    let r3 = &y;

    println!("r1 vs r2 (same var): {:?}", compare_value_vs_identity(r1, r2));
    println!("r1 vs r3 (diff var, same val): {:?}", compare_value_vs_identity(r1, r3));

    // Explicit dereference
    let rr1 = &r1; // &&i32
    println!("sum_nested_refs(&&x, &y) = {}", sum_nested_refs(rr1, r3));

    // Thin vs Fat Pointer Sizes (64-bit সিস্টেমে 8 bytes vs 16 bytes)
    println!("\n--- Pointer Sizes ---");
    println!("&i32 (Thin pointer): {} bytes", size_of::<&i32>());
    println!("&String (Thin pointer to Stack header): {} bytes", size_of::<&String>());
    println!("&str (Fat pointer: ptr + len): {} bytes", size_of::<&str>());
    println!("&[i32] (Fat pointer: ptr + len): {} bytes", size_of::<&[i32]>());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_value_vs_identity() {
        let a = 5;
        let b = 5;
        assert_eq!(compare_value_vs_identity(&a, &a), (true, true));
        assert_eq!(compare_value_vs_identity(&a, &b), (true, false));
    }

    #[test]
    fn test_pointer_sizes() {
        let word = size_of::<usize>();
        assert_eq!(size_of::<&i32>(), word);
        assert_eq!(size_of::<&str>(), 2 * word);
        assert_eq!(size_of::<&[u8]>(), 2 * word);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Optional References instead of Null: C++-এ "no value" বোঝাতে `nullptr` ব্যবহার হয়।
//    Rust-এ null reference নেই; তার বদলে `Option<&T>` ব্যবহার হয়, যা Null Pointer
//    Optimization (NPO)-এর কারণে মেমরিতে `&T`-এর সমান সাইজ (8 bytes) নেয়!
// 2. Method Auto-Deref: `r1.abs()` লেখার সময় `r1` যদি `&&&i32` হয় তবুও Rust যতবার
//    প্রয়োজন ততবার `*` বসিয়ে মেথড খুঁজে নেয়; কিন্তু arithmetic বা comparison-এ `*` লাগে।
