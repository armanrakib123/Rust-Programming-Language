//! # `Fn` Trait (`Fn(&self, Args) -> Output`)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - যেকোনো read-only, repeatable, এবং thread-safe (`Sync` হলে shared across threads)
//!   callback, validator, বা route handler-এ `Fn` ব্যবহৃত হয়।
//! - Trait hierarchy: `Fn: FnMut` এবং `FnMut: FnOnce`!
//!   অর্থাৎ প্রতিটি `Fn` ক্লোজার স্বয়ংক্রিয়ভাবে `FnMut` এবং `FnOnce`-ও বটে!
//!
//! Core Concepts:
//! - `Fn::call(&self, args)` — এটি shared reference (`&self`) নেয়।
//! - অর্থাৎ ক্লোজারটি তার captured environment-কে mutate বা consume করে না, তাই এটি
//!   সীমাহীন বার এবং এমনকি একাধিক thread থেকে একসাথে (concurrently) কল করা সম্ভব!
//!
//! Time & Space Complexity:
//! - `O(1)` dispatch (static generic হলে inlineable)।

/// একটি Thread-safe বা Reusable Validation Runner যা `Fn` trait bound নেয়।
/// `Fn` নেওয়ার ফলে caller-কে `mut` binding রাখতে হয় না এবং একসাথে multiple call নিরাপদ।
pub fn validate_all<F>(inputs: &[&str], validator: &F) -> Vec<bool>
where
    F: Fn(&str) -> bool,
{
    let mut results = Vec::with_capacity(inputs.len());
    for &item in inputs {
        results.push(validator(item));
    }
    results
}

/// একটি Struct-এ `Fn` closure সংরক্ষণ করার উদাহরণ (Strategy Pattern)
pub struct RatePolicy<F>
where
    F: Fn(u32) -> bool,
{
    pub name: &'static str,
    allow_fn: F,
}

impl<F> RatePolicy<F>
where
    F: Fn(u32) -> bool,
{
    pub fn new(name: &'static str, allow_fn: F) -> Self {
        Self { name, allow_fn }
    }

    pub fn is_allowed(&self, current_rps: u32) -> bool {
        // লক্ষ্য করুন `&self` দিয়েই `self.allow_fn` কল করা যাচ্ছে কারণ এটি `Fn`!
        (self.allow_fn)(current_rps)
    }
}

fn main() {
    let min_len = 4;
    let is_valid_token = |s: &str| s.len() >= min_len && s.is_ascii();

    let tokens = ["ab", "rust_ok", "hi", "google_sre"];
    println!("Validation results: {:?}", validate_all(&tokens, &is_valid_token));

    let max_rps = 1000;
    let policy = RatePolicy::new("StandardTier", |rps| rps <= max_rps);
    println!("Policy '{}' allows 500 RPS? {}", policy.name, policy.is_allowed(500));
    println!("Policy '{}' allows 1500 RPS? {}", policy.name, policy.is_allowed(1500));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fn_validator_reusability() {
        let prefix = "prod_";
        let checker = |s: &str| s.starts_with(prefix);
        let res = validate_all(&["prod_a", "dev_b", "prod_c"], &checker);
        assert_eq!(res, vec![true, false, true]);
        // `&checker` এখনো ব্যবহারযোগ্য
        assert!(checker("prod_x"));
    }

    #[test]
    fn test_rate_policy_with_immutable_self() {
        let policy = RatePolicy::new("Burst", |rps| rps < 100);
        assert!(policy.is_allowed(99));
        assert!(!policy.is_allowed(100));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Function Calling Syntax on Struct Fields: `(self.allow_fn)(arg)`—এখানে parentheses
//    দরকার, কারণ `self.allow_fn(arg)` লিখলে compiler `allow_fn` নামের method খুঁজবে!
// 2. Trait Hierarchy Mnemonic:
//    `Fn` -> `&self` (অসীম বার, mutate করে না)
//    `FnMut` -> `&mut self` (অসীম বার, mutate করতে পারে)
//    `FnOnce` -> `self` (অন্তত একবার, consume করতে পারে)
