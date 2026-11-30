//! # 016: Trait Specialization Concepts (স্পেশালাইজেশন ধারণা ও Stable Rust বিকল্প)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Generic implementation-এর পাশাপাশি একটি নির্দিষ্ট টাইপের (যেমন `u8` বা `Vec<u8>`) জন্য
//!   দ্রুততর specialized implementation দেওয়াকে **Specialization** বলে।
//! - Full specialization এখনো Nightly feature (`#![feature(specialization)]`), কারণ lifetimes-এর
//!   সাথে soundness ঝুঁকি আছে (`min_specialization` নিরাপদ subset)।
//! - কিন্তু **Stable Rust**-এ Autoref Specialization বা Newtype/Trait-wrapper প্যাটার্ন দিয়ে অনেক
//!   জায়গায় একই কাজ করা যায়!

use std::fmt::Display;

/// Stable Rust-এ Type-directed Wrapper দিয়ে Specialized Fast Path তৈরির উপায়
pub trait FastSerialize {
    fn serialize_fast(&self) -> String;
}

impl FastSerialize for String {
    fn serialize_fast(&self) -> String {
        format!("\"{}\"", self) // String-এর জন্য fast path
    }
}

impl FastSerialize for [u8] {
    fn serialize_fast(&self) -> String {
        format!("bytes({})", self.len()) // Byte slice-এর জন্য optimized path
    }
}

/// Generic fallback wrapper
pub struct GenericDisplay<'a, T: Display>(pub &'a T);

impl<T: Display> FastSerialize for GenericDisplay<'_, T> {
    fn serialize_fast(&self) -> String {
        self.0.to_string()
    }
}

fn main() {
    let s = String::from("hello");
    let raw: &[u8] = b"binary_blob";
    let num = 99;
    println!("String: {}", s.serialize_fast());
    println!("Bytes: {}", raw.serialize_fast());
    println!("Fallback Display: {}", GenericDisplay(&num).serialize_fast());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stable_specialization_pattern() {
        assert_eq!(String::from("ok").serialize_fast(), "\"ok\"");
        assert_eq!(b"abcd".as_slice().serialize_fast(), "bytes(4)");
        assert_eq!(GenericDisplay(&123).serialize_fast(), "123");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. কেন full specialization stable হয়নি? কারণ lifetime-dependent specialization compile-time-এ
//    soundness ভাঙতে পারে (`'static` vs `'a` runtime-এ আলাদা নয় — type erasure!)।
