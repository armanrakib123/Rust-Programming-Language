//! # 008: Scalar Data Types (স্কেলার ডেটা টাইপ ও ওভারফ্লো সেফটি)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! সিস্টেম প্রোগ্রামিং ও ফিন্যান্সিয়াল/ক্রিপ্টো কোডে integer width (`i8`..`i128`, `isize`/`usize`),
//! floating-point precision (`f32` vs `f64`), UTF-8 `char` (৪ বাইট), এবং integer overflow
//! (`checked_*`, `saturating_*`, `wrapping_*`) গভীরভাবে না বুঝলে মারাত্মক নিরাপত্তা ত্রুটি হয়।
//!
//! ## Rust's 4 Scalar Types
//! 1. **Integers**: Signed (`i8`, `i16`, `i32`, `i64`, `i128`, `isize`), Unsigned (`u8`..`u128`, `usize`)
//! 2. **Floating-Point**: `f32` (Single precision), `f64` (Double precision - Default, IEEE 754)
//! 3. **Booleans**: `bool` (`true` বা `false`, মেমোরিতে `1 byte`)
//! 4. **Characters**: `char` (`4 bytes` Unicode Scalar Value—তাই 'ব' বা '🦀' রাখা যায়!)

use std::mem::size_of;

/// নিরাপদ অ্যাকাউন্ট ব্যালেন্স আপডেট: `checked_add` / `checked_sub` ব্যবহার করে overflow/underflow রোখা।
fn transfer_cents(from: u64, to: u64, amount: u64) -> Result<(u64, u64), &'static str> {
    let new_from = from.checked_sub(amount).ok_or("Insufficient funds (underflow prevented)")?;
    let new_to = to.checked_add(amount).ok_or("Recipient balance overflow prevented")?;
    Ok((new_from, new_to))
}

/// ফ্লোটিং পয়েন্ট তুলনা: IEEE 754-এ `0.1 + 0.2 == 0.3` মিথ্যা! তাই `epsilon` দিয়ে তুলনা করতে হয়।
fn approx_equal(a: f64, b: f64, epsilon: f64) -> bool {
    (a - b).abs() < epsilon
}

fn main() {
    // 1. Integer literals (Underscore রিডেবিলিটি বাড়ায়)
    let million: i32 = 1_000_000;
    let hex_val: u16 = 0xff_00;
    let byte_val: u8 = b'A'; // ASCII 65
    println!("million={}, hex={}, byte='A'={}", million, hex_val, byte_val);

    // 2. Float precision pitfall demo
    let sum = 0.1_f64 + 0.2_f64;
    println!("0.1 + 0.2 == 0.3? exact={}, approx={}", sum == 0.3, approx_equal(sum, 0.3, 1e-12));

    // 3. Unicode `char` (4 bytes) বনাম `bool` (1 byte)
    let bangla_char: char = 'অ';
    let crab: char = '🦀';
    println!(
        "char '{}' & '{}', sizeof(char)={} bytes, sizeof(bool)={} byte",
        bangla_char,
        crab,
        size_of::<char>(),
        size_of::<bool>()
    );

    // 4. Overflow-safe arithmetic
    println!("Safe transfer: {:?}", transfer_cents(1000, 500, 250));
    println!("Underflow guard: {:?}", transfer_cents(100, 500, 250));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_overflow_and_underflow_protection() {
        assert_eq!(transfer_cents(500, 100, 200), Ok((300, 300)));
        assert!(transfer_cents(100, 0, 101).is_err());
        assert!(transfer_cents(50, u64::MAX, 1).is_err());
    }

    #[test]
    fn test_float_approx_equal() {
        assert!((0.1_f64 + 0.2_f64 - 0.3_f64).abs() > 0.0);
        assert!(approx_equal(0.1 + 0.2, 0.3, 1e-12));
    }

    #[test]
    fn test_scalar_sizes() {
        assert_eq!(size_of::<bool>(), 1);
        assert_eq!(size_of::<char>(), 4);
        assert_eq!(size_of::<i64>(), 8);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Financial Calculation Rule: টাকা-পয়সার হিসাবে কখনোই `f32`/`f64` ব্যবহার করবেন না!
//    সর্বদা `i64`/`u64` (cents/paisa হিসেবে) বা `rust_decimal` ব্যবহার করুন।
// 2. `usize` / `isize`: অ্যারে ইনডেক্সিং ও পয়েন্টার সাইজের জন্য ব্যবহৃত হয় (64-bit সিস্টেমে 8 bytes)।
// 3. `char` vs String: একটি `char` সবসময় ৪ বাইট (UTF-32), কিন্তু `&str`/`String` মেমোরিতে
//    UTF-8 এনকোডেড (ASCII ১ বাইট, বাংলা অক্ষর সাধারণত ৩ বাইট, ইমোজি ৪ বাইট)।
