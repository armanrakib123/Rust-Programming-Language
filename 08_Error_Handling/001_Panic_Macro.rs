//! # Panic Macro (`panic!`) - অপরিবর্তনীয় ত্রুটির তাৎক্ষণিক সংকেত
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! Rust-এ `panic!` হলো এমন একটি মেকানিজম যা প্রোগ্রামকে তখনই থামিয়ে দেয় যখন এমন কোনো
//! **Unrecoverable State** বা **Invariant Violation** ঘটে যেখান থেকে নিরাপদে এগিয়ে যাওয়া অসম্ভব।
//! Google বা Meta-র মতো স্কেলে, একটি সার্ভারে silent data corruption হওয়ার চেয়ে fast-fail (crash & restart)
//! অনেক বেশি নিরাপদ।
//!
//! ## Core Concepts:
//! 1. **Unwinding vs Aborting**: ডিফল্টভাবে `panic!` হলে Rust **Stack Unwinding** করে—অর্থাৎ কল স্ট্যাকের
//!    উপরের দিকে উঠে প্রতিটি ফাংশনের লোকাল ভেরিয়েবলের `Drop` trait চালায় (memory/resource cleanup)।
//!    `Cargo.toml`-এ `panic = "abort"` সেট করলে unwinding না করে সরাসরি OS প্রক্রিয়াটি বন্ধ করে দেয়,
//!    যা বাইনারি সাইজ কমায় ও embedded/high-perf সিস্টেমে ব্যবহৃত হয়।
//! 2. **Backtrace (`RUST_BACKTRACE=1`)**: প্যানিক হওয়ার সময় কল স্ট্যাক ট্রেস করার জন্য এনভায়রনমেন্ট ভেরিয়েবল।
//! 3. **`std::panic::catch_unwind`**: FFI বা Web Server-এর থ্রেড পুল (যেমন Tokio/Actix worker thread)
//!    বাঁচাতে প্যানিক ধরে ফেলার উপায়, তবে এটি সাধারণ Error Handling-এর বিকল্প নয়!

use std::panic;

/// একটি অ্যারে ইনডেক্স নিরাপদে অ্যাক্সেস করার পরিবর্তে প্যানিক প্রদর্শন।
/// `index >= slice.len()` হলে Rust নিজেই bounds-check করে `panic!` ট্রিগার করে,
/// যা C/C++-এর মতো Buffer Overflow (Undefined Behavior) হতে দেয় না।
fn strict_get(slice: &[i32], index: usize) -> i32 {
    if index >= slice.len() {
        // কাস্টম মেসেজ ও ফরম্যাট আর্গুমেন্টসহ panic! ম্যাক্রো ব্যবহার
        panic!(
            "গুরুতর ত্রুটি (Out of Bounds): স্লাইসের দৈর্ঘ্য {} কিন্তু ইনডেক্স চাওয়া হয়েছে {}",
            slice.len(),
            index
        );
    }
    slice[index]
}

/// গাণিতিক Invariant যাচাই: ভাজক কখনোই শূন্য হওয়া উচিত নয় এমন অভ্যন্তরীণ কন্ট্রাক্ট।
/// যখন কলার প্রোগ্রামের ভুল যুক্তি (Bug) ধরা পড়ে, তখন `panic!` ব্যবহার করা হয়।
fn divide_invariant(numerator: i64, denominator: i64) -> i64 {
    assert!(
        denominator != 0,
        "Invariant ভঙ্গ হয়েছে: denominator শূন্য হতে পারে না!"
    );
    numerator / denominator
}

/// `Drop` trait দিয়ে Stack Unwinding প্রদর্শন করার জন্য একটি স্ট্রাক্ট।
struct ResourceGuard {
    name: String,
}

impl Drop for ResourceGuard {
    fn drop(&mut self) {
        // প্যানিক হলেও Stack Unwinding-এর সময় এই মেথডটি স্বয়ংক্রিয়ভাবে চলবে
        println!("[Drop Cleanup] রিসোর্স মুক্ত করা হচ্ছে: {}", self.name);
    }
}

/// `catch_unwind` ব্যবহার করে প্যানিককে থ্রেড বাউন্ডারিতে ধরে ফেলা।
/// এটি সার্ভার ক্র্যাশ না করে একটি রিকোয়েস্ট আইসোলেট করতে সাহায্য করে।
fn run_isolated_task(should_panic: bool) -> Result<i32, &'static str> {
    let result = panic::catch_unwind(|| {
        let _guard = ResourceGuard {
            name: String::from("DB_Connection_Handle"),
        };
        if should_panic {
            panic!("অপ্রত্যাশিত অভ্যন্তরীণ ত্রুটি ঘটেছে!");
        }
        divide_invariant(100, 5)
    });

    match result {
        Ok(val) => Ok(val),
        Err(_) => Err("টাস্কটি প্যানিক করেছে, কিন্তু catch_unwind দ্বারা সার্ভিস সুরক্ষিত আছে"),
    }
}

fn main() {
    println!("=== Panic Macro ও Stack Unwinding ডেমো ===");

    // ১. স্বাভাবিক কেস: কোনো প্যানিক হবে না
    let data = [10, 20, 30];
    println!("strict_get(1) = {}", strict_get(&data, 1));

    // ২. নিরাপদ আইসোলেটেড টাস্ক (সফল)
    match run_isolated_task(false) {
        Ok(v) => println!("টাস্ক সফল, ফলাফল: {}", v),
        Err(e) => println!("ত্রুটি: {}", e),
    }

    // ৩. প্যানিক ট্রিগার ও catch_unwind দ্বারা Stack Unwinding পর্যবেক্ষণ
    // লক্ষ্য করুন: ResourceGuard-এর drop() মেথড প্যানিক হওয়ার পরও কল হবে!
    match run_isolated_task(true) {
        Ok(v) => println!("টাস্ক সফল, ফলাফল: {}", v),
        Err(e) => println!("প্যানিক ধরা পড়েছে: {}", e),
    }

    println!("প্রোগ্রাম প্যানিক সামলে স্বাভাবিকভাবে শেষ হয়েছে।");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strict_get_valid() {
        let arr = [5, 15, 25];
        assert_eq!(strict_get(&arr, 2), 25);
    }

    #[test]
    #[should_panic(expected = "Out of Bounds")]
    fn test_strict_get_panics_out_of_bounds() {
        let arr = [5, 15];
        strict_get(&arr, 5);
    }

    #[test]
    #[should_panic(expected = "denominator শূন্য হতে পারে না")]
    fn test_divide_invariant_zero_panic() {
        divide_invariant(10, 0);
    }

    #[test]
    fn test_catch_unwind_recovers() {
        let res = run_isolated_task(true);
        assert!(res.is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. কখনোই Control Flow (যেমন ইউজার ইনপুট ভ্যালিডেশন বা নেটওয়ার্ক টাইমআউট) সামলাতে `panic!` বা `catch_unwind`
//    ব্যবহার করবেন না। `catch_unwind` কেবল FFI boundary বা thread pool isolation-এর জন্য।
// ২. `panic = "abort"` হলে `catch_unwind` কাজ করবে না এবং `Drop`ও চলবে না—এটি ইন্টারভিউতে প্রায়ই জিজ্ঞাসা করা হয়।
// ৩. `todo!()`, `unimplemented!()`, এবং `unreachable!()` ম্যাক্রোগুলো অভ্যন্তরীণভাবে `panic!()`-ই কল করে।
// ৪. Production-এ প্যানিক লগিংয়ের জন্য `std::panic::set_hook` ব্যবহার করে structured logs/metrics পাঠানো যায়।
