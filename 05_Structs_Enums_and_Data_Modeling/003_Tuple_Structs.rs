//! # 003: Tuple Structs & The Newtype Pattern (টাপল স্ট্রাক্ট ও নিউটাইপ প্যাটার্ন)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! ১৯৯৯ সালে NASA-র Mars Climate Orbiter ধ্বংস হয়েছিল একটি unit mismatch বাগের কারণে
//! (Pound-seconds বনাম Newton-seconds একই `float` টাইপ ছিল!)।
//! Rust-এ **Tuple Struct** ব্যবহার করে **Newtype Pattern** তৈরি করলে compile-time-এ শূন্য
//! runtime overhead-এ strong type safety নিশ্চিত করা যায়!
//!
//! ## Core Concepts:
//! - Tuple struct-এ field-গুলোর নাম থাকে না, কেবল type থাকে (`struct Meters(f64);`)।
//! - **Newtype Pattern**: `struct UserId(u64);` এবং `struct OrderId(u64);` সম্পূর্ণ ভিন্ন দুটি type;
//!   ভুলেও একটির জায়গায় আরেকটি পাস করা যাবে না (Compile-time Type Safety)।
//! - **Zero-cost abstraction**: Runtime-এ `UserId(42)` ঠিক `u64`-এর সমান মেমোরি ও স্পিড ব্যবহার করে।
//! - **Orphan Rule bypass**: বাইরের crate-এর trait (যেমন `Display`) বাইরের type (`Vec<T>`)-এ
//!   ইমপ্লিমেন্ট করতে Newtype wrapper (`struct Wrapper(Vec<String>);`) ব্যবহৃত হয়।

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Meters(f64);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Seconds(f64);

#[derive(Debug, Clone, Copy, PartialEq)]
struct MetersPerSecond(f64);

/// Compile-time unit-safe velocity calculation:
/// `Seconds` ও `Meters` অদলবদল করে পাস করলে সাথে সাথে compile error দেবে!
fn calculate_velocity(distance: Meters, time: Seconds) -> Option<MetersPerSecond> {
    if time.0 <= 0.0 {
        return None;
    }
    Some(MetersPerSecond(distance.0 / time.0))
}

/// Orphan Rule বাইপাস করার জন্য `Vec<String>`-এর ওপর Newtype wrapper, যাতে `Display` ইমপ্লিমেন্ট করা যায়।
struct CommaSeparatedList(Vec<String>);

impl fmt::Display for CommaSeparatedList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}

/// RGB Color Tuple Struct
#[derive(Debug, PartialEq, Eq)]
struct Color(u8, u8, u8);

fn main() {
    println!("=== 003: Tuple Structs & Newtype Pattern ===");

    let dist = Meters(100.0);
    let time = Seconds(9.58);
    if let Some(speed) = calculate_velocity(dist, time) {
        println!("Velocity: {:.2} m/s", speed.0);
    }

    let list = CommaSeparatedList(vec!["Google".into(), "Rust".into(), "Systems".into()]);
    println!("Formatted Newtype: {}", list);

    let red = Color(255, 0, 0);
    let Color(r, g, b) = red; // Tuple struct destructuring
    println!("RGB: ({}, {}, {})", r, g, b);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_velocity_newtype() {
        let v = calculate_velocity(Meters(50.0), Seconds(5.0)).unwrap();
        assert!((v.0 - 10.0).abs() < f64::EPSILON);
        assert_eq!(calculate_velocity(Meters(50.0), Seconds(0.0)), None);
    }

    #[test]
    fn test_newtype_size_zero_overhead() {
        assert_eq!(std::mem::size_of::<Meters>(), std::mem::size_of::<f64>());
    }

    #[test]
    fn test_display_wrapper() {
        let c = CommaSeparatedList(vec!["a".into(), "b".into()]);
        assert_eq!(c.to_string(), "[a, b]");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Google Rust Style Guide-এ ID ও Unit-এর জন্য `u64`/`f64` সরাসরি ব্যবহার না করে Newtype
//    (`struct RequestId(u64)`) ব্যবহারের পরামর্শ দেওয়া হয়—এটি argument-swapping bug পুরোপুরি দূর করে।
// 2. Newtype-এর ভেতরের value access করতে `.0` লিখতে হয়; তবে ergonomics-এর জন্য `Deref` বা
//    `.into_inner()` / `as_ref()` মেথড দেওয়া হয়। (তবে `Deref` কেবল smart pointer-এর ক্ষেত্রেই উচিত)।
