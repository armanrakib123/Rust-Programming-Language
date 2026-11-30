//! # 003: String Creation Methods
//!
//! এই ফাইলে Rust-এ `String` তৈরি করার বিভিন্ন উপায় এবং তাদের performance/ergonomics তুলনা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - লুপ বা হট-পাথে `String::new()` বনাম `String::with_capacity(n)`-এর সঠিক ব্যবহার memory reallocation কমায়।
//! - `Cow<'a, str>` (Clone-on-Write) ব্যবহার করে অপ্রয়োজনীয় heap allocation এড়ানো যায়।
//!
//! ## Core Concepts:
//! - `String::new()`: কোনো heap allocation ছাড়াই খালি String তৈরি করে (`capacity == 0`)।
//! - `String::with_capacity(n)`: শুরুতেই `n` bytes বরাদ্দ করে, ফলে `O(1)` amortized reallocation এড়ানো যায়।
//! - `String::from("...")` vs `"..." .to_string()` vs `"..." .to_owned()`: সবই একই কাজ করে (`From<&str>` ব্যবহার করে)।

use std::borrow::Cow;

/// আগে থেকেই exact capacity জেনে String তৈরি (Zero reallocation)
pub fn build_repeated_char(ch: char, count: usize) -> String {
    let byte_len = ch.len_utf8() * count;
    let mut s = String::with_capacity(byte_len);
    for _ in 0..count {
        s.push(ch);
    }
    s
}

/// Raw UTF-8 bytes থেকে safely String তৈরি (Validation সহ)
pub fn from_utf8_bytes(bytes: Vec<u8>) -> Result<String, std::string::FromUtf8Error> {
    // In-place UTF-8 validate করে; সফল হলে কোনো extra copy ছাড়াই Vec<u8> -> String হয়!
    String::from_utf8(bytes)
}

/// Lossy conversion: Invalid UTF-8 byte থাকলে '' (U+FFFD) দিয়ে replace করে
pub fn from_bytes_lossy(bytes: &[u8]) -> Cow<'_, str> {
    String::from_utf8_lossy(bytes)
}

fn main() {
    // ১. খালি String (Heap-এ কোনো allocation হয় না যতক্ষণ না কিছু push করা হয়)
    let empty = String::new();
    println!("Empty cap: {}, len: {}", empty.capacity(), empty.len());

    // ২. Literal থেকে String তৈরির ৩টি idiomatic উপায়
    let a = String::from("Rust");
    let b = "Rust".to_string();
    let c = "Rust".to_owned();
    assert_eq!(a, b);
    assert_eq!(b, c);

    // ৩. Pre-allocated capacity সহ তৈরি
    let stars = build_repeated_char('*', 10);
    println!("Stars: {} (cap: {})", stars, stars.capacity());

    // ৪. Bytes থেকে String তৈরি (Network packet parsing-এ খুব কাজে লাগে)
    let raw_ok = vec![70, 65, 65, 78, 71]; // "FAANG"
    match from_utf8_bytes(raw_ok) {
        Ok(s) => println!("Valid UTF-8 String: {}", s),
        Err(e) => println!("Invalid UTF-8: {}", e),
    }

    // ৫. Invalid UTF-8 bytes-এর জন্য lossy conversion
    let raw_bad = [b'H', b'i', 0xFF, b'!'];
    println!("Lossy String: {}", from_bytes_lossy(&raw_bad));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_string_has_zero_capacity() {
        let s = String::new();
        assert_eq!(s.len(), 0);
        assert_eq!(s.capacity(), 0);
    }

    #[test]
    fn test_with_capacity_avoids_reallocation() {
        let s = build_repeated_char('a', 50);
        assert_eq!(s.len(), 50);
        assert!(s.capacity() >= 50);
    }

    #[test]
    fn test_from_utf8_valid_and_invalid() {
        assert_eq!(from_utf8_bytes(b"OK".to_vec()).unwrap(), "OK");
        assert!(from_utf8_bytes(vec![0xFF, 0xFE]).is_err());
    }

    #[test]
    fn test_lossy_replaces_invalid_bytes() {
        let cow = from_bytes_lossy(&[b'A', 0xFF, b'B']);
        assert_eq!(cow, "A\u{FFFD}B");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `String::from("abc")` বনাম `"abc".to_owned()`: আধুনিক Rust-এ উভয়ের machine code অভিন্ন।
//    তবে `"abc".to_owned()` স্পষ্টভাবে বোঝায় যে একটি borrowed slice থেকে owned copy তৈরি হচ্ছে।
// 2. `String::from_utf8(vec)` O(n) UTF-8 validation করে কিন্তু memory move করে না (O(1) allocation),
//    কারণ `String` ভেতরে একটি `Vec<u8>`-ই ধারণ করে!
// 3. `String::from_utf8_unchecked` হলো `unsafe` — invalid UTF-8 দিলে Undefined Behavior (UB) হয়।
