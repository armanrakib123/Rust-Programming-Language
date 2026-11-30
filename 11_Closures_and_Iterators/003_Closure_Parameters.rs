//! # Closures as Function Parameters (ফাংশন প্যারামিটার হিসেবে ক্লোজার)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Higher-Order Functions (যেমন `retry_with_backoff`, `sort_by`, `execute_in_tx`)
//!   ডিজাইন করার সময় ক্লোজার কীভাবে parameter হিসেবে নেওয়া হয়—`impl Fn` নাকি `<F: Fn>` নাকি
//!   `&dyn Fn`—তা জানা Production Rust-এর মূল দক্ষতা।
//!
//! Core Concepts:
//! 1. **Static Dispatch (`impl Fn(...)` বা `<F: Fn(...)>`)**:
//!    - Monomorphization হয়, compiler inline করতে পারে (সর্বোচ্চ স্পিড)।
//!    - সীমাবদ্ধতা: একই ফাংশনে `if/else` দিয়ে দুটি ভিন্ন ক্লোজার পাস করা যায় না যদি না `dyn` হয়।
//! 2. **Dynamic Dispatch (`&dyn Fn(...)` বা `Box<dyn Fn(...)>`)**:
//!    - Binary size ছোট রাখে, heterogeneous collection (`Vec<Box<dyn Fn()>>`) রাখতে পারে।
//!    - সামান্য vtable indirection cost আছে।
//!
//! Time & Space Complexity:
//! - Static dispatch: `O(1)` inlined call, zero heap allocation।
//! - `Box<dyn Fn>`: 1 heap allocation + 1 fat pointer indirection।

/// Static Dispatch ব্যবহার করে একটি Generic Retry Executor।
/// Hot path বা performance-critical code-এ এটি স্ট্যান্ডার্ড।
pub fn retry_operation<F, T, E>(max_attempts: usize, mut op: F) -> Result<T, E>
where
    F: FnMut() -> Result<T, E>,
{
    assert!(max_attempts > 0, "max_attempts must be at least 1");
    let mut attempt = 0;
    loop {
        attempt += 1;
        match op() {
            Ok(val) => return Ok(val),
            Err(err) => {
                if attempt >= max_attempts {
                    return Err(err);
                }
            }
        }
    }
}

/// Dynamic Dispatch (`&[&dyn Fn(i32) -> i32]`): একই slice-এ একাধিক আলাদা ক্লোজার রাখা যায়!
pub fn run_pipeline_dynamic(mut val: i32, stages: &[&dyn Fn(i32) -> i32]) -> i32 {
    for stage in stages {
        val = stage(val);
    }
    val
}

fn main() {
    // 1. Static Dispatch Retry Demo
    let mut tries = 0;
    let res = retry_operation(3, || {
        tries += 1;
        if tries < 3 {
            Err("transient network error")
        } else {
            Ok("HTTP 200 OK")
        }
    });
    println!("Retry result after {} tries: {:?}", tries, res);

    // 2. Dynamic Dispatch Pipeline Demo (ভিন্ন ভিন্ন ক্লোজার একই array-তে!)
    let offset = 10;
    let add_offset = |x: i32| x + offset;
    let double = |x: i32| x * 2;
    let stages: [&dyn Fn(i32) -> i32; 2] = [&add_offset, &double];

    println!("Dynamic pipeline(5) = {}", run_pipeline_dynamic(5, &stages));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_retry_succeeds_on_last_attempt() {
        let mut count = 0;
        let out = retry_operation(4, || {
            count += 1;
            if count == 4 { Ok(42) } else { Err("fail") }
        });
        assert_eq!(out, Ok(42));
    }

    #[test]
    fn test_retry_exhausts_and_returns_err() {
        let out: Result<(), &str> = retry_operation(2, || Err("permanent"));
        assert_eq!(out, Err("permanent"));
    }

    #[test]
    fn test_dynamic_pipeline() {
        let f1 = |x: i32| x + 3;
        let f2 = |x: i32| x * x;
        assert_eq!(run_pipeline_dynamic(2, &[&f1, &f2]), 25);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `impl Fn` vs `<F: Fn>`: `fn foo(f: impl Fn())` দেখতে পরিষ্কার, তবে caller যদি turbofish
//    (`foo::<MyType>`) ব্যবহার করতে চায়, তখন `<F: Fn()>` লেখা ভালো।
// 2. `FnMut` না `Fn`? Parameter হিসেবে ক্লোজার নেওয়ার সময় সবচেয়ে কম restrictive trait
//    (`FnOnce` -> `FnMut` -> `Fn`) বেছে নিন! যেমন `retry` একবারের বেশি চলে তাই `FnMut` যথেষ্ট;
//    অহেতুক `Fn` চাইলে caller state mutate করতে পারবে না!
