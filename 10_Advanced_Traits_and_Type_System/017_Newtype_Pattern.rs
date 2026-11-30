//! # Newtype Pattern (নিউটাইপ প্যাটার্ন: `struct Wrapper(Inner)`)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - দুটি গুরুত্বপূর্ণ উদ্দেশ্যে Newtype Pattern ব্যবহৃত হয়:
//!   1. **Type Safety (Unit/Domain Separation)**: যেমন `UserId(u64)` ও `OrderId(u64)` দুটোই `u64`
//!      হলেও কখনোই ভুল করে `order_id`-কে `user_id`-র জায়গায় pass করা যাবে না (Compile-time error!)।
//!   2. **Orphan Rule Bypass**: আপনার crate-এর বাইরের কোনো Type-এর (যেমন `Vec<T>`) উপর
//!      বাইরের কোনো Trait (যেমন `Display`) সরাসরি implement করা যায় না। কিন্তু Newtype wrapper
//!      তৈরি করে তার উপর তা করা যায়!
//!
//! Core Concepts:
//! - Single-field tuple struct (`struct Meters(f64);`) runtime-এ সম্পূর্ণ **Zero-Cost**—memory
//!   layout হুবহু inner type-এর সমান (`#[repr(transparent)]` দিলে C FFI-তেও identical)।
//!
//! Time & Space Complexity:
//! - Runtime overhead: শূন্য (`0` extra bytes, `0` extra instructions)।

use std::fmt;
use std::ops::Add;

/// Domain-specific Newtypes (Orphan rule ও Unit mismatch দুটোই সমাধান করে)
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UserId(pub u64);

#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OrderId(pub u64);

/// Physical unit safety: `Meters` এবং `Milliseconds` কখনো ভুল করে যোগ করা যাবে না!
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meters(pub f64);

impl Add for Meters {
    type Output = Meters;
    fn add(self, rhs: Meters) -> Self::Output {
        Meters(self.0 + rhs.0)
    }
}

/// Orphan Rule Bypass উদাহরণ:
/// আমরা `Vec<String>` এর উপর সরাসরি `fmt::Display` implement করতে পারি না (দুটোই `std`-এর),
/// কিন্তু আমাদের নিজস্ব Newtype `CsvRow(Vec<String>)`-এর উপর পারি!
pub struct CsvRow(pub Vec<String>);

impl fmt::Display for CsvRow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.join(","))
    }
}

pub fn fetch_order_for_user(user: UserId, order: OrderId) -> String {
    format!("Fetching Order #{} for User #{}", order.0, user.0)
}

fn main() {
    let uid = UserId(101);
    let oid = OrderId(5005);
    println!("{}", fetch_order_for_user(uid, oid));
    // নিচের লাইনটি আনকমেন্ট করলে Compile Error হবে (Type Safety!):
    // fetch_order_for_user(oid, uid);

    let d1 = Meters(12.5);
    let d2 = Meters(7.5);
    println!("Total distance: {:?}", d1 + d2);

    let row = CsvRow(vec![String::from("alice"), String::from("eng"), String::from("L6")]);
    println!("CSV Row: {}", row);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;

    #[test]
    fn test_newtype_is_zero_cost() {
        assert_eq!(size_of::<UserId>(), size_of::<u64>());
        assert_eq!(size_of::<OrderId>(), size_of::<u64>());
    }

    #[test]
    fn test_orphan_rule_bypass_display() {
        let row = CsvRow(vec![String::from("a"), String::from("b")]);
        assert_eq!(row.to_string(), "a,b");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Mars Climate Orbiter Bug: NASA-র $125M মহাকাশযান ধ্বংস হয়েছিল metric ও imperial unit
//    মিশিয়ে ফেলায়। Rust-এ Newtype Pattern compile-time-এই এই ধরনের catastrophic bug রোধ করে!
// 2. Visibility Control: `pub struct UserId(u64);` (inner field private) রাখলে কেবল validated
//    constructor (`UserId::parse(...)`) দিয়েই value তৈরি করা যাবে।
// 3. Orphan Rule (Coherence): Rust compiler নিশ্চিত করে যে কোনো crate-ই যেন অজান্তে
//    অন্য crate-এর `(Type, Trait)` pair-এর জন্য conflicting implementation লিখতে না পারে।
