//! # 018: Trait Implementations for External Types (Orphan Rule ও Newtype Pattern)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এর **Orphan Rule (Coherence)** না বুঝলে বড় codebase-এ compile error-এ আটকে যেতে হয়।
//! - Standard library বা 3rd-party crate-এর টাইপে নিজের trait বা বাইরের trait যোগ করার সঠিক উপায়
//!   ইন্টারভিউয়ের জন্য অত্যন্ত জরুরি।
//!
//! ## Core Concepts:
//! - **Orphan Rule**: আপনি `impl Trait for Type` কেবল তখনই লিখতে পারবেন যখন **Trait** অথবা **Type**
//!   দুটির অন্তত একটি আপনার বর্তমান crate-এর ভেতরে তৈরি (local) হয়।
//! - বাইরের trait + বাইরের type (যেমন `impl Display for Vec<i32>`) সরাসরি লেখা নিষিদ্ধ।
//! - **সমাধান**: **Newtype Pattern** (`struct Wrapper(Vec<i32>);`) ব্যবহার করে local type বানানো।

use std::fmt;

/// Local Trait: বাইরের `i64` বা `String`-এর ওপর এটি সরাসরি implement করা যায়।
pub trait JsonSafe {
    fn to_json_value(&self) -> String;
}

impl JsonSafe for i64 {
    fn to_json_value(&self) -> String {
        self.to_string()
    }
}

impl JsonSafe for str {
    fn to_json_value(&self) -> String {
        format!("\"{}\"", self.replace('"', "\\\""))
    }
}

/// Newtype Pattern: বাইরের `fmt::Display` trait-কে বাইরের `Vec<String>`-এ implement করতে wrapper নিলাম।
pub struct PrettyList(pub Vec<String>);

impl fmt::Display for PrettyList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}

fn main() {
    let n: i64 = 2026;
    println!("i64 JSON: {}", n.to_json_value());
    println!("str JSON: {}", "hello \"rust\"".to_json_value());

    let list = PrettyList(vec!["Google".into(), "Meta".into(), "Amazon".into()]);
    println!("PrettyList Display: {}", list);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_external_type_impl() {
        assert_eq!(42_i64.to_json_value(), "42");
        assert_eq!("a\"b".to_json_value(), "\"a\\\"b\"");
    }

    #[test]
    fn test_newtype_display() {
        let p = PrettyList(vec!["X".into(), "Y".into()]);
        assert_eq!(p.to_string(), "[X, Y]");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Orphan Rule কেন আছে? কারণ দুটি আলাদা crate যদি একই `impl Display for Vec<T>` লেখে,
//    তবে দুই crate একসাথে link করলে conflict (incoherence) তৈরি হবে।
// 2. Newtype (`struct MyVec(Vec<T>)`) runtime-এ **Zero Memory Overhead** নেয় (compiler unwrap করে দেয়)।
