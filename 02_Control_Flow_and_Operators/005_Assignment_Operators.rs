//! # Topic: Assignment Operators (অ্যাসাইনমেন্ট অপারেটরসমূহ)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এ variable default-ভাবে immutable; mutation করতে হলে `mut` প্রয়োজন।
//! - C/C++-এর মতো Rust-এ assignment (`a = b = 5`) একটি value রিটার্ন করে না; এটি unit type `()`
//!   রিটার্ন করে! ফলে `if (x = 5)`-এর মতো মারাত্মক bug Rust compile-time-এই আটকে দেয়।
//!
//! ## Core Concepts:
//! - Simple Assignment: `=`
//! - Compound Assignment: `+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `|=`, `^=`, `<<=`, `>>=`
//! - Rust-এ `++` বা `--` অপারেটর নেই (ambiguous side-effects এড়াতে `x += 1` লিখতে হয়)।
//! - Move semantics-এর সাথে assignment: `let b = a;` non-Copy টাইপের ownership move করে।

/// Running total এবং bitmask আপডেট করার জন্য compound assignment-এর ব্যবহার।
pub fn accumulate_and_mask(values: &[i32]) -> (i32, u32) {
    let mut sum = 0;
    let mut seen_mod4_mask: u32 = 0;

    for &v in values {
        // Compound addition assignment
        sum += v;
        // প্রতিটি মানের mod 4 position-এ bit set করা
        let bucket = v.rem_euclid(4) as u32;
        seen_mod4_mask |= 1 << bucket;
    }

    (sum, seen_mod4_mask)
}

/// Custom struct-এ `AddAssign` trait implement করলে `+=` ব্যবহার করা যায়।
use std::ops::AddAssign;

#[derive(Debug, PartialEq)]
struct Counter {
    count: i64,
}

impl AddAssign<i64> for Counter {
    fn add_assign(&mut self, rhs: i64) {
        self.count += rhs;
    }
}

fn main() {
    let mut score = 10;
    score += 5;  // score = 15
    score *= 2;  // score = 30
    score -= 4;  // score = 26
    score /= 3;  // score = 8
    score %= 5;  // score = 3
    println!("Final score: {}", score);

    // Assignment expression রিটার্ন করে `()` (unit type), assigned value নয়
    let mut x = 1;
    let unit_val = x = 42;
    println!("x = {}, assignment result = {:?}", x, unit_val);

    // Destructuring assignment (Rust 1.59+): দুইটি ভ্যালু swap করা temp ছাড়াই
    let (mut a, mut b) = (10, 20);
    (a, b) = (b, a);
    println!("Swapped: a={}, b={}", a, b);

    // Custom AddAssign ব্যবহার
    let mut c = Counter { count: 100 };
    c += 25;
    println!("Counter: {:?}", c);

    let (total, mask) = accumulate_and_mask(&[1, 2, 5, 7]);
    println!("Total = {}, mod4 mask = {:04b}", total, mask);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_accumulate_and_mask() {
        let (sum, mask) = accumulate_and_mask(&[0, 1, 2, 3]);
        assert_eq!(sum, 6);
        assert_eq!(mask, 0b1111);
    }

    #[test]
    fn test_custom_add_assign() {
        let mut c = Counter { count: 0 };
        c += 10;
        c += -3;
        assert_eq!(c, Counter { count: 7 });
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. No `++` or `--`: Rust-এ `i++` বা `++i` নেই। `i += 1` লিখুন।
// 2. Chained Assignment কাজ করে না: `a = b = 0;` দিলে `a`-এর টাইপ `()` হয়ে যাবে এবং
//    type mismatch error দেবে। প্রতিটি আলাদা লাইনে assign করুন।
// 3. `=` vs `==` Bug Prevention: Rust-এ `=` unit `()` রিটার্ন করায় `if x = 5` কখনোই
//    compile হবে না, যা C/C++-এর একটি বিখ্যাত vulnerability class দূর করে।
