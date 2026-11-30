//! # 007: Clippy Linting (ক্লিপি লিন্টিং ও কোড কোয়ালিটি)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! `clippy` হলো Rust-এর অফিসিয়াল Static Analyzer, যাতে ৭০০+ এর বেশি লিন্ট রুল রয়েছে।
//! এটি শুধু স্টাইল নয়, বরং performance bottleneck (যেমন অপ্রয়োজনীয় `.clone()`),
//! correctness bug (যেমন float comparison), এবং security issue আগেভাগে ধরে দেয়।
//!
//! ## Exact CLI Commands & `Cargo.toml`
//! ```bash
//! cargo clippy                                    # ডিফল্ট লিন্ট চেক
//! cargo clippy --all-targets --all-features -- -D warnings  # CI strict mode
//! cargo clippy --fix                              # অটোমেটিক ফিক্স অ্যাপ্লাই
//! ```
//!
//! ```toml
//! # Cargo.toml-এ প্রোজেক্ট-ওয়াইড Clippy lints (Rust 1.74+)
//! [lints.clippy]
//! all = "warn"
//! pedantic = "warn"
//! unwrap_used = "deny"   # Production-এ panic এড়াতে `.unwrap()` নিষিদ্ধ করা
//! ```

/// ক্লিপির সাধারণ অ্যান্টি-প্যাটার্ন বনাম ইডিওমেটিক রাস্ট উদাহরণ।
mod lint_examples {
    /// অকারণ `clone()` এড়ানো (`clippy::redundant_clone` ও slice preference)।
    /// খারাপ: `fn first_char(s: String) -> Option<char>` (ownership নেয় বা clone লাগে)
    /// ভালো: `&str` slice নেওয়া (Zero-copy)।
    pub fn first_char(s: &str) -> Option<char> {
        s.chars().next()
    }

    /// `clippy::len_zero`: `vec.len() == 0` এর বদলে `vec.is_empty()` ব্যবহার করা।
    pub fn has_items<T>(items: &[T]) -> bool {
        !items.is_empty()
    }

    /// `clippy::unwrap_used` এড়ানো: `unwrap()` এর বদলে `Result`/`Option` হ্যান্ডেল করা।
    pub fn safe_divide(numerator: i64, denominator: i64) -> Option<i64> {
        numerator.checked_div(denominator)
    }

    /// `clippy::needless_range_loop`: `for i in 0..slice.len()` এর বদলে iterator ব্যবহার।
    /// Iterator ব্যবহার করলে compiler bounds-check এলিমিনেট করতে পারে!
    pub fn sum_even_values(nums: &[i32]) -> i32 {
        nums.iter().copied().filter(|n| n % 2 == 0).sum()
    }
}

fn main() {
    let text = "Google Rust";
    println!("First char: {:?}", lint_examples::first_char(text));

    let data = [10, 15, 20, 25];
    println!("Has items: {}", lint_examples::has_items(&data));
    println!("Sum of evens: {}", lint_examples::sum_even_values(&data));
    println!("Safe div 10/0: {:?}", lint_examples::safe_divide(10, 0));
}

#[cfg(test)]
mod tests {
    use super::lint_examples::*;

    #[test]
    fn test_idiomatic_helpers() {
        assert_eq!(first_char(""), None);
        assert_eq!(first_char("বাংলা"), Some('ব'));
        assert!(!has_items::<i32>(&[]));
        assert_eq!(sum_even_values(&[1, 2, 3, 4]), 6);
        assert_eq!(safe_divide(10, 0), None);
        assert_eq!(safe_divide(i64::MIN, -1), None); // Overflow protection!
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Bounds Check Elimination: `for i in 0..v.len() { v[i] }` লিখলে প্রতিবার bounds check
//    হতে পারে; iterator (`v.iter()`) ব্যবহার করলে LLVM আরও ভালো অপ্টিমাইজ করতে পারে।
// 2. Production Rule: ব্যাকএন্ড সার্ভিসে `#[deny(clippy::unwrap_used, clippy::expect_used)]`
//    ব্যবহার করে সম্ভাব্য panic-গুলোকে compile-time-এই আটকানো হয়।
// 3. `checked_div`: `i64::MIN / -1` করলে panic হয় (overflow); `checked_div` সেটি `None` দেয়।
