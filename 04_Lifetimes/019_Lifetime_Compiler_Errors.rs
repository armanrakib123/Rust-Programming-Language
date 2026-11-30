//! # 019: Common Lifetime Compiler Errors & Fixes (সাধারণ লাইফটাইম এরর ও সমাধান)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! Real-world ডেভেলপমেন্ট ও coding interview-এ `E0597`, `E0515`, `E0499`, `E0502`, `E0621`-এর মতো
//! error message-গুলো দেখে দ্রুত মূল কারণ (root cause) শনাক্ত করে idiomatic fix দিতে পারা
//! অত্যন্ত মূল্যবান দক্ষতা।
//!
//! ## Core Concepts (সবচেয়ে বেশি দেখা ৫টি Error এবং সমাধান):
//! 1. **E0515 (Cannot return value referencing local variable)**: Owned data return করুন বা caller buffer নিন।
//! 2. **E0597 (`borrowed value does not live long enough`)**: Scope বাড়ান বা clone/owned ব্যবহার করুন।
//! 3. **E0499 / E0502 (Multiple mutable borrows / Mut + Immut overlap)**: Scope ছোট করুন (NLL)।
//! 4. **E0621 (Explicit lifetime required in type)**: Signature-এ `'a` যোগ করুন।
//! 5. **Loop-এ mutable borrow retention (NLL limitation)**: `entry()` API বা index ব্যবহার করুন।

use std::collections::HashMap;

/// Fix for E0515: Local String-এর reference না ফিরিয়ে owned `String` ফেরত দেওয়া।
/// Broken: `fn build_greeting(name: &str) -> &str { let s = format!("Hi {}", name); &s }`
fn build_greeting_fixed(name: &str) -> String {
    format!("Hi, {}!", name)
}

/// Fix for E0621 / E0106: Explicit lifetime annotation যোগ করা।
fn pick_first<'a>(a: &'a str, _b: &str) -> &'a str {
    a
}

/// Fix for Borrow Checker limitation in HashMap lookup-then-insert:
/// Broken pattern:
/// `if let Some(v) = map.get(k) { return v; }`
/// `map.insert(k.to_string(), default);` -> Error: `map` still borrowed!
/// Idiomatic Fix: `HashMap::entry` API ব্যবহার করা।
fn get_or_insert_counter<'m>(map: &'m mut HashMap<String, usize>, key: &str) -> &'m mut usize {
    map.entry(key.to_string()).or_insert(0)
}

/// Fix for E0502 (Mutable borrow while immutable borrow is active):
/// আগে read করে primitive `Copy` value বা clone নিয়ে immutable borrow শেষ করা, তারপর mutate করা।
fn append_if_missing(items: &mut Vec<i32>, target: i32) {
    let exists = items.contains(&target); // immutable borrow এখানেই শেষ (NLL)
    if !exists {
        items.push(target); // এখন mutable borrow সম্পূর্ণ নিরাপদ
    }
}

fn main() {
    println!("=== 019: Lifetime Compiler Errors & Fixes ===");
    println!("{}", build_greeting_fixed("Engineer"));
    println!("Picked: {}", pick_first("KeepMe", "IgnoreMe"));

    let mut counts = HashMap::new();
    *get_or_insert_counter(&mut counts, "login_attempts") += 1;
    *get_or_insert_counter(&mut counts, "login_attempts") += 1;
    println!("Counts: {:?}", counts);

    let mut nums = vec![1, 2, 3];
    append_if_missing(&mut nums, 4);
    append_if_missing(&mut nums, 2);
    println!("Nums: {:?}", nums);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entry_api_fix() {
        let mut map = HashMap::new();
        *get_or_insert_counter(&mut map, "hits") += 5;
        assert_eq!(map.get("hits"), Some(&5));
    }

    #[test]
    fn test_append_if_missing() {
        let mut v = vec![10, 20];
        append_if_missing(&mut v, 20);
        append_if_missing(&mut v, 30);
        assert_eq!(v, vec![10, 20, 30]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. যখন কোনো `if let Some(v) = map.get(k) { return v; }` কোডে Borrow Checker অভিযোগ করে যে
//    `map` এখনো borrowed, তখন মনে রাখবেন এটি বর্তমান NLL-এর একটি পরিচিত সীমাবদ্ধতা (যা ভবিষ্যৎ
//    Polonius borrow checker-এ ঠিক হবে)। বর্তমান সমাধান: `entry()` API বা lookup-এর পর `get_mut()`।
// 2. কখনোই Borrow Checker-কে হারাতে `unsafe` দিয়ে lifetime cast করবেন না—99% ক্ষেত্রে
//    ownership model সামান্য রিফ্যাক্টর করলেই 100% safe সমাধান পাওয়া যায়।
