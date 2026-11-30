//! # Proptest Basics in Rust
//! 
//! এই মডিউলে `proptest` ক্রেট ব্যবহার করে অটোমেটেড প্রপার্টি-বেসড টেস্টিং করার পদ্ধতি দেখানো হয়েছে।
//!
//! ## Cargo.toml Dependencies:
//! ```toml
//! [dev-dependencies]
//! proptest = "1.4"
//! ```
//!
//! ## Core Concepts:
//! 1. **`proptest!` macro**: র্যান্ডম জেনারেটেড ইনপুট দিয়ে প্রপার্টি টেস্ট রান করে।
//! 2. **Strategies**: কোন ধরণের ডেটা জেনারেট হবে (যেমন: `any::<i32>()`, `0..100`) তা কন্ট্রোল করা।

use proptest::prelude::*;

pub fn add_overflow_safe(a: i32, b: i32) -> i32 {
    a.saturating_add(b)
}

fn main() {
    println!("=== Proptest Basics Demo ===");
    println!("Saturating add: {}", add_overflow_safe(i32::MAX, 100));
}

#[cfg(test)]
mod tests {
    use super::*;

    proptest! {
        #[test]
        fn test_saturating_add_never_panics(a in any::<i32>(), b in any::<i32>()) {
            // প্রপার্টি: saturating_add কখনো প্যানিক করবে না
            let _res = add_overflow_safe(a, b);
        }

        #[test]
        fn test_addition_commutative(a in -1000..1000i32, b in -1000..1000i32) {
            // প্রপার্টি: a + b == b + a
            prop_assert_eq!(add_overflow_safe(a, b), add_overflow_safe(b, a));
        }
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. **Range Bounds**: প্রোপটেস্টে বিশাল রেঞ্জ দিলে টেস্ট স্লো হতে পারে, তাই উপযুক্ত ডোমেইন বা রেঞ্জ (যেমন `-1000..1000`) নির্ধারণ করুন।
// 2. **Invariants Checking**: গাণিতিক অ্যালগরিদম বা পার্সার লেখার সময় প্রোপটেস্ট অমূল্য সম্পদ।
