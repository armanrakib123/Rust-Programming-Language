//! # 012: Type Casting and Conversions (টাইপ কাস্টিং ও নিরাপদ রূপান্তর)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! C/C++-এ implicit type coercion (যেমন `int` থেকে `short` বা `unsigned` থেকে `signed`)
//! নীরবে ডেটা নষ্ট (truncation) ও বাগ তৈরি করে। Rust-এ **কোনো implicit numeric coercion নেই**!
//! এখানে দুই ধরনের কনভার্শন আছে:
//! 1. `as` keyword: Raw primitive casting (যেমন `i32 as i64`, কিন্তু বড় টাইপ থেকে ছোট টাইপে
//!    `as` ডেটা কেটে দিতে পারে—Lossy!)।
//! 2. `From` / `Into` (Lossless) এবং `TryFrom` / `TryInto` (Fallible—প্রোডাকশন স্ট্যান্ডার্ড!)।

/// নিরাপদ রূপান্তর: `TryFrom` দিয়ে চেক করা যাতে ডেটা নষ্ট না হয়।
fn safe_usize_to_u16(len: usize) -> Result<u16, &'static str> {
    u16::try_from(len).map_err(|_| "Length exceeds u16::MAX (65535); truncation prevented!")
}

/// Lossless ওয়েডেনিং: `u16` থেকে `u64` সবসময় নিরাপদ, তাই `u64::from()` ব্যবহার করা শ্রেয়।
fn widen_port_to_u64(port: u16) -> u64 {
    u64::from(port)
}

fn main() {
    // 1. `From` (Lossless conversion - Compiler guaranteed safe)
    let small_port: u16 = 8080;
    let wide_port = widen_port_to_u64(small_port);
    println!("Widened port: {}", wide_port);

    // 2. `as` Pitfall Demonstration (Lossy truncation!)
    let big: u32 = 300;
    let truncated: u8 = big as u8; // 300 % 256 = 44 (নীরবে ডেটা হারিয়ে গেল!)
    println!("Lossy `300_u32 as u8` = {} (DANGEROUS if unintended!)", truncated);

    // 3. `TryFrom` (Production-grade safe narrowing)
    println!("TryFrom 1024  -> {:?}", safe_usize_to_u16(1024));
    println!("TryFrom 70000 -> {:?}", safe_usize_to_u16(70_000));

    // 4. Float to Int via `as` (Saturating conversion in modern Rust)
    let pi = 3.99_f64;
    println!("3.99 as i32 (truncates toward zero) = {}", pi as i32);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_try_from_prevents_truncation() {
        assert_eq!(safe_usize_to_u16(65_535), Ok(65_535));
        assert!(safe_usize_to_u16(65_536).is_err());
    }

    #[test]
    fn test_lossless_from() {
        assert_eq!(widen_port_to_u64(443), 443_u64);
    }

    #[test]
    fn test_as_truncation_behavior() {
        assert_eq!(300_u32 as u8, 44);
        assert_eq!((-1_i8) as u8, 255); // Two's complement bit reinterpretation
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Clippy Lints: প্রোডাকশন কোডে `clippy::cast_possible_truncation` এবং `clippy::cast_sign_loss`
//    চালু রাখলে অসতর্ক `as` কাস্টিং ধরা পড়ে।
// 2. `From` vs `as`: `u32` থেকে `u64` করতে `x as u64`-এর বদলে `u64::from(x)` লিখুন। কারণ
//    ভবিষ্যতে যদি `x`-এর টাইপ বদলে `u128` হয়, `u64::from(x)` কম্পাইল এরর দিয়ে বাঁচাবে,
//    কিন্তু `as u64` নীরবে ডেটা কেটে দেবে!
// 3. `TryFrom`: নেটওয়ার্ক প্যাকেট বা ইউজার ইনপুটের সাইজ কাস্টিংয়ে সর্বদা `TryFrom` ব্যবহার করুন।
