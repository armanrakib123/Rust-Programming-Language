//! # 001: Lifetime Fundamentals (লাইফটাইম-এর মূল ভিত্তি)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! C/C++-এ Dangling Pointer বা Use-After-Free বাগগুলো সবচেয়ে মারাত্মক security vulnerability
//! তৈরি করে (যেমন Google Chrome ও Android-এর ~70% high-severity bugs মেমোরি সেফটি সংক্রান্ত)।
//! Rust কোনো Garbage Collector ছাড়াই compile-time-এ Borrow Checker ও **Lifetimes** ব্যবহার করে
//! নিশ্চিত করে যে কোনো reference তার আসল ডেটার চেয়ে বেশি সময় বেঁচে থাকবে না।
//!
//! ## Core Concepts:
//! - প্রতিটি reference-এর একটি **Lifetime** (একটি scope বা region) থাকে, যা compile-time-এ ট্র্যাক হয়।
//! - Lifetime মানে ডেটা কতক্ষণ মেমোরিতে থাকবে তা পরিবর্তন করা নয়; বরং দুটি reference-এর scope-এর সম্পর্ক
//!   যাচাই করা।
//! - **NLL (Non-Lexical Lifetimes)**: আধুনিক Rust-এ reference-এর lifetime তার শেষ ব্যবহার (last use)-এ
//!   শেষ হয়, block-এর `}`-এ নয়।

/// একটি reference কতক্ষণ valid থাকে তা Scope-ভিত্তিকভাবে দেখানোর ফাংশন।
/// এখানে `x`-এর scope `r`-এর scope-কে সম্পূর্ণভাবে cover (outlive) করতে হবে।
fn demonstrate_valid_scope() -> usize {
    let data = String::from("Google Rust Systems"); // `data` Heap-এ allocated হলো (owner: `data`)
    let r: &String = &data; // `r` হলো `data`-এর একটি immutable reference (borrow শুরু)
    let len = r.len(); // এখানে `r`-এর শেষ ব্যবহার (NLL অনুযায়ী এখানেই `r`-এর lifetime শেষ)
    // নিচের লাইনে `data` যদি move বা drop হতো তবুও সমস্যা হতো না, কারণ `r` আর ব্যবহৃত হচ্ছে না।
    println!("String: '{}', Length: {}", data, len);
    len
}

/// Non-Lexical Lifetimes (NLL)-এর একটি চমৎকার উদাহরণ।
/// পুরনো Rust-এ এটি compile হতো না, কিন্তু NLL-এর কারণে এটি নিরাপদ ও valid।
fn demonstrate_nll() -> String {
    let mut text = String::from("FAANG");
    let r1 = &text; // immutable borrow শুরু
    let r2 = &text; // একাধিক immutable borrow বৈধ
    println!("Read-only borrows: {} and {}", r1, r2);
    // `r1` এবং `r2`-এর আর কোনো ব্যবহার নেই, তাই তাদের lifetime এখানেই শেষ!

    let r_mut = &mut text; // এখন mutable borrow নেওয়া সম্পূর্ণ বৈধ
    r_mut.push_str(" Engineer");
    text
}

/// নিচের কমেন্ট করা কোডটি কেন compile হবে না তার ব্যাখ্যা:
/// ```compile_fail
/// let r;
/// {
///     let x = 42;
///     r = &x; // Error: `x` does not live long enough!
/// } // `x` এখানে drop হয়ে যাবে, কিন্তু `r` বাইরের scope-এ বেঁচে থাকবে -> Dangling Reference!
/// println!("{}", r);
/// ```
fn safe_value_return() -> i32 {
    let r;
    {
        let x = 42; // `i32` একটি `Copy` type
        r = x; // Reference না নিয়ে value copy করলে কোনো dangling pointer তৈরি হয় না
    }
    r
}

fn main() {
    println!("=== 001: Lifetime Fundamentals ===");
    let len = demonstrate_valid_scope();
    println!("Calculated length: {}", len);

    let updated = demonstrate_nll();
    println!("Updated via NLL: {}", updated);

    let val = safe_value_return();
    println!("Safe copied value: {}", val);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_scope_length() {
        assert_eq!(demonstrate_valid_scope(), 19);
    }

    #[test]
    fn test_nll_mutation() {
        assert_eq!(demonstrate_nll(), "FAANG Engineer");
    }

    #[test]
    fn test_safe_copy() {
        assert_eq!(safe_value_return(), 42);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Interview-এ প্রায়ই জিজ্ঞেস করা হয়: "Lifetime annotation কি কোনো variable-এর মেমোরি স্থায়িত্ব বাড়ায়?"
//    উত্তর: না! Lifetime annotation runtime-এ কোনো প্রভাব ফেলে না (zero-cost abstraction)।
//    এটি শুধু compiler-কে বলে দেয় একাধিক reference-এর scope কীভাবে সম্পর্কিত।
// 2. NLL (Non-Lexical Lifetimes) Rust 2018-এ এসেছে; এর ফলে borrow-এর মেয়াদ শেষ হয় তার last usage-এ,
//    lexical block-এর `}`-এ নয়।
// 3. Common Pitfall: কোনো local variable-এর reference (`&local`) ফাংশন থেকে return করার চেষ্টা করা।
//    সমাধান: Owned value (`String`, `Vec<T>`) return করুন অথবা caller-এর দেওয়া reference থেকে slice ফেরত দিন।
