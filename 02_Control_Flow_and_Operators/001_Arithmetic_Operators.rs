//! # Topic: Arithmetic Operators (গাণিতিক অপারেটরসমূহ)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Systems Programming ও Competitive Programming-এ integer overflow, division by zero,
//!   এবং floating-point precision loss অত্যন্ত সাধারণ bug।
//! - Rust Debug mode-এ integer overflow হলে `panic!` করে, কিন্তু Release mode-এ
//!   two's complement wrap-around হয়। এই আচরণ না জানলে security vulnerability হতে পারে।
//!
//! ## Core Concepts:
//! - Operators: `+`, `-`, `*`, `/`, `%` (Remainder, Modulo নয় নেগেটিভ সংখ্যার ক্ষেত্রে)
//! - Safe Arithmetic Methods: `checked_add`, `wrapping_add`, `saturating_add`, `overflowing_add`
//! - Time Complexity: O(1) per primitive arithmetic operation

/// নিরাপদ যোগফল নির্ণয় করে; overflow হলে `None` রিটার্ন করে।
///
/// # Arguments
/// * `a` - প্রথম `i32` সংখ্যা
/// * `b` - দ্বিতীয় `i32` সংখ্যা
pub fn safe_add(a: i32, b: i32) -> Option<i32> {
    // checked_add() overflow হলে panic না করে Option::None দেয়
    a.checked_add(b)
}

/// দুইটি সংখ্যার ভাগফল ও ভাগশেষ একসাথে রিটার্ন করে; শূন্য দিয়ে ভাগ করলে `Err` দেয়।
pub fn safe_div_rem(dividend: i64, divisor: i64) -> Result<(i64, i64), &'static str> {
    if divisor == 0 {
        // Division by zero runtime panic আটকাতে early return
        return Err("শূন্য (0) দিয়ে ভাগ করা সম্ভব নয়!");
    }
    // i64::MIN / -1 করলে signed overflow হয়, তাই checked_div ব্যবহার করা নিরাপদ
    let quotient = dividend
        .checked_div(divisor)
        .ok_or("Signed division overflow হয়েছে!")?;
    let remainder = dividend % divisor;
    Ok((quotient, remainder))
}

/// Saturation arithmetic: limit-এর বাইরে গেলে clamp করে (যেমন audio/graphics processing-এ)।
pub fn clamp_pixel_brightness(current: u8, delta: u8) -> u8 {
    // u8-এর সর্বোচ্চ মান 255; saturating_add করলে 255-এর বেশি হলে 255-এ আটকে থাকবে
    current.saturating_add(delta)
}

fn main() {
    let a = 17;
    let b = 5;

    // মৌলিক গাণিতিক অপারেশন
    println!("যোগ: {} + {} = {}", a, b, a + b);
    println!("বিয়োগ: {} - {} = {}", a, b, a - b);
    println!("গুণ: {} * {} = {}", a, b, a * b);
    println!("ভাগ (integer truncation): {} / {} = {}", a, b, a / b);
    println!("ভাগশেষ (remainder): {} % {} = {}", a, b, a % b);

    // নেগেটিভ সংখ্যার ক্ষেত্রে `%` চিহ্ন dividend-এর চিহ্ন অনুসরণ করে
    println!("নেগেটিভ remainder: -17 % 5 = {}", -17 % 5);

    // Checked, Wrapping, Saturating demo
    println!("Safe add (i32::MAX + 1): {:?}", safe_add(i32::MAX, 1));
    println!("Wrapping add (255u8 + 2): {}", 255u8.wrapping_add(2));
    println!("Saturating pixel (240 + 30): {}", clamp_pixel_brightness(240, 30));

    // Floating-point ভাগ (type explicit হতে হবে, Rust implicit coercion করে না)
    let float_div = (a as f64) / (b as f64);
    println!("Float division: {:.2}", float_div);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_add_normal_and_overflow() {
        assert_eq!(safe_add(10, 20), Some(30));
        assert_eq!(safe_add(i32::MAX, 1), None);
        assert_eq!(safe_add(i32::MIN, -1), None);
    }

    #[test]
    fn test_safe_div_rem_edge_cases() {
        assert_eq!(safe_div_rem(17, 5), Ok((3, 2)));
        assert!(safe_div_rem(10, 0).is_err());
        assert!(safe_div_rem(i64::MIN, -1).is_err());
    }

    #[test]
    fn test_saturating_brightness() {
        assert_eq!(clamp_pixel_brightness(100, 50), 150);
        assert_eq!(clamp_pixel_brightness(250, 20), 255);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Implicit Type Conversion নেই: Rust-এ `i32 + i64` বা `i32 + f64` সরাসরি করা যায় না;
//    `as` বা `From`/`TryFrom` ব্যবহার করতে হয়।
// 2. Debug vs Release Overflow: ইন্টারভিউতে financial বা crypto code লেখার সময়
//    সরাসরি `+` বা `*`-এর বদলে `checked_*` মেথড ব্যবহার করলে senior-level awareness প্রমাণিত হয়।
// 3. `i32::MIN.abs()` বা `i64::MIN / -1` দুইটিই overflow করে — edge case হিসেবে মাথায় রাখুন।
