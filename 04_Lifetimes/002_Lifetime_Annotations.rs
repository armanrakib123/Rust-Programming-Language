//! # 002: Lifetime Annotations (লাইফটাইম অ্যানোটেশন সিনট্যাক্স ও অর্থ)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! যখন একটি ফাংশন একাধিক reference নেয় এবং একটি reference return করে, তখন Rust compiler
//! একা বুঝতে পারে না return করা reference-টি কোন input parameter-এর সাথে যুক্ত।
//! এই অস্পষ্টতা দূর করতেই `'a` (tick-a) ধরনের Generic Lifetime Annotation ব্যবহার করা হয়।
//!
//! ## Core Concepts:
//! - সিনট্যাক্স: `&'a T` (immutable reference with lifetime `'a`), `&'a mut T` (mutable reference).
//! - `'a` কোনো নির্দিষ্ট সময়কাল নয়, বরং একটি generic placeholder—যার মানে "উভয় reference-ই অন্তত `'a`
//!   সময়কাল (অর্থাৎ দুটির মধ্যে ছোট scope-টি) পর্যন্ত valid থাকবে"।
//! - Time Complexity: O(1) — Compile-time check মাত্র, runtime overhead শূন্য।

/// দুটি string slice-এর মধ্যে যেটি দীর্ঘতর সেটি return করে।
/// এখানে `'a` বোঝায়: `x`, `y`, এবং return করা `&'a str`—সবগুলোই অন্তত `'a` পর্যন্ত valid।
/// বাস্তবে `'a` হবে `x` ও `y`-এর lifetime-এর intersection (ছোটটি)।
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() {
        x
    } else {
        y
    }
}

/// Explicit lifetime annotation সহ প্রথম element খোঁজার ফাংশন।
/// এটি দেখায় কীভাবে slice ও reference-এ একই `'a` ব্যবহার হয়।
fn first_or_default<'a>(items: &'a [&'a str], fallback: &'a str) -> &'a str {
    match items.first() {
        Some(first) => first,
        None => fallback,
    }
}

fn main() {
    println!("=== 002: Lifetime Annotations ===");

    let s1 = String::from("Distributed Systems");
    let result;
    {
        let s2 = String::from("Rust");
        // এখানে `'a` হলো `s2`-এর ছোট scope-টি।
        // তাই `result`-কে এই inner scope-এর ভেতরেই ব্যবহার করতে হবে।
        result = longest(s1.as_str(), s2.as_str());
        println!("Longest inside inner scope: {}", result);
    }

    // যদি `s1` ও `s2` একই scope-এ থাকে, তবে `result` পুরো scope জুড়ে valid।
    let a = "Google";
    let b = "Meta";
    println!("Longest in same scope: {}", longest(a, b));

    let list = ["Alpha", "Beta"];
    println!("First or default: {}", first_or_default(&list, "Fallback"));
    println!("Empty list default: {}", first_or_default(&[], "Fallback"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_longest_picks_longer() {
        let a = String::from("short");
        let b = String::from("much longer string");
        assert_eq!(longest(&a, &b), "much longer string");
    }

    #[test]
    fn test_longest_equal_length() {
        assert_eq!(longest("rust", "code"), "rust");
    }

    #[test]
    fn test_first_or_default() {
        let empty: [&str; 0] = [];
        assert_eq!(first_or_default(&empty, "none"), "none");
        let items = ["first", "second"];
        assert_eq!(first_or_default(&items, "none"), "first");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `&'a T` এবং `&'a mut T`-এর মধ্যে পার্থক্য: `&'a mut T` শুধু exclusive access দেয়,
//    এবং এর lifetime invariance তৈরি করে (পরে Subtyping ফাইলে বিস্তারিত দেখব)।
// 2. Common Pitfall: `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str` লিখে ভেতরের
//    scope-এ থাকা `s2` পাস করে `result`-কে বাইরের scope-এ ব্যবহার করা।
//    Compiler error দেবে: `s2` does not live long enough! কারণ `'a` ছোট scope-টিতে সংকুচিত হয়।
// 3. প্রচলিত নামকরণ: `'a`, `'b`, `'c` অথবা অর্থবহ নাম যেমন `'ctx`, `'req`, `'buf`।
