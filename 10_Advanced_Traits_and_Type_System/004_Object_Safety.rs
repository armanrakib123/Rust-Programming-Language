//! # Object Safety / Dyn Compatibility (অবজেক্ট সেফটি)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - প্রতিটি Trait দিয়ে `dyn Trait` (Trait Object) তৈরি করা যায় না। কেন কিছু Trait
//!   Object-Safe নয় এবং কীভাবে সেগুলোকে Object-Safe বানানো যায়—এটি Rust সিনিয়র
//!   ইন্টারভিউয়ের অন্যতম ক্লাসিক প্রশ্ন।
//!
//! Core Concepts (Object Safety-এর নিয়মাবলী):
//! একটি Trait `dyn Trait` হতে হলে (Dyn-Compatible হতে হলে):
//! 1. Trait-টির কোনো Supertrait `Self: Sized` হতে পারবে না।
//! 2. Method-গুলোতে:
//!    - Return type `Self` হতে পারবে না (কারণ `dyn Trait`-এর size compile-time-এ অজানা)।
//!    - Generic type parameter থাকতে পারবে না (vtable fixed size-এর, অসীম generic instance রাখতে পারে না)।
//!    - Receiver থাকতে হবে (`&self`, `&mut self`, `Box<Self>`, ইত্যাদি); অথবা `where Self: Sized` দিয়ে exclude করতে হবে।
//!
//! Time & Space Complexity:
//! - Compile-time check; runtime-এ কেবল vtable dispatch (`O(1)`).

/// এই Trait-টি Object-Safe নয় যদি সরাসরি `clone_box` না করে `Clone` return করে।
/// নিচে দেখানো হয়েছে কীভাবে `where Self: Sized` ব্যবহার করে Non-Object-Safe method-কে
/// vtable থেকে বাদ দিয়ে পুরো Trait-কে Object-Safe রাখা যায়।
pub trait CachePolicy {
    /// Object-safe method: `&self` receiver, কোনো generic বা `Self` return নেই।
    fn policy_name(&self) -> &'static str;

    /// Object-safe method: runtime-এ eviction সিদ্ধান্ত নেয়।
    fn should_evict(&self, age_secs: u64) -> bool;

    /// Non-object-safe method-কে `where Self: Sized` দিয়ে আলাদা করা হয়েছে!
    /// ফলে concrete type-এ `default_instance()` কল করা যাবে, আবার `dyn CachePolicy`-ও তৈরি করা যাবে।
    fn default_capacity_hint() -> usize
    where
        Self: Sized,
    {
        1024
    }
}

/// Object-Safe উপায়ে Trait Object ক্লোন করার প্রোডাকশন প্যাটার্ন (`Clone` নিজে Object-Safe নয়!)
pub trait CloneablePolicy: CachePolicy {
    fn clone_boxed(&self) -> Box<dyn CloneablePolicy>;
}

#[derive(Clone)]
pub struct TtlPolicy {
    pub max_age_secs: u64,
}

impl CachePolicy for TtlPolicy {
    fn policy_name(&self) -> &'static str {
        "TTL"
    }

    fn should_evict(&self, age_secs: u64) -> bool {
        age_secs > self.max_age_secs
    }
}

impl CloneablePolicy for TtlPolicy {
    fn clone_boxed(&self) -> Box<dyn CloneablePolicy> {
        Box::new(self.clone())
    }
}

/// যদি কোনো struct-এ `dyn CachePolicy` ব্যবহার করা হয়, compiler নিশ্চিত থাকে যে
/// vtable-এ কেবল object-safe methods-ই আছে।
pub fn run_eviction_check(policy: &dyn CachePolicy, age_secs: u64) -> String {
    format!(
        "Policy={} | age={}s | evict={}",
        policy.policy_name(),
        age_secs,
        policy.should_evict(age_secs)
    )
}

fn main() {
    let ttl = TtlPolicy { max_age_secs: 60 };
    // Concrete type থেকে `where Self: Sized` method কল করা যাচ্ছে
    println!("Default capacity hint: {}", TtlPolicy::default_capacity_hint());

    // `dyn CachePolicy` হিসেবে ব্যবহার
    println!("{}", run_eviction_check(&ttl, 120));

    // `Box<dyn CloneablePolicy>` ক্লোন করার ডেমো
    let boxed: Box<dyn CloneablePolicy> = Box::new(ttl);
    let cloned_box = boxed.clone_boxed();
    println!("Cloned policy name: {}", cloned_box.policy_name());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_object_safe_dispatch() {
        let p = TtlPolicy { max_age_secs: 30 };
        let dyn_ref: &dyn CachePolicy = &p;
        assert!(!dyn_ref.should_evict(30));
        assert!(dyn_ref.should_evict(31));
    }

    #[test]
    fn test_clone_boxed_pattern() {
        let original: Box<dyn CloneablePolicy> = Box::new(TtlPolicy { max_age_secs: 10 });
        let copy = original.clone_boxed();
        assert_eq!(copy.policy_name(), "TTL");
        assert!(copy.should_evict(15));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `Clone` ও `Eq` কেন Object-Safe নয়?
//    - `Clone::clone(&self) -> Self` রিটার্ন করে `Self` (অজানা সাইজ)।
//    - `PartialEq::eq(&self, other: &Self)` অন্য একটি `Self` নেয়, কিন্তু দুটি `dyn Trait`-এর
//      আসল concrete type runtime-এ ভিন্ন হতে পারে!
// 2. Solution Pattern: `where Self: Sized` বা `Box<dyn MyTrait>` রিটার্ন করা (যেমন `dyn-clone` crate করে)।
// 3. `Iterator` Object-Safe কি না? হ্যাঁ! `Box<dyn Iterator<Item = i32>>` বৈধ কারণ `next(&mut self)`
//    `Option<Self::Item>` রিটার্ন করে এবং Associated Type নির্দিষ্ট (`Item = i32`) করা থাকে।
