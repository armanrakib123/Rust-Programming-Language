//! # 001: Rust Debugging Basics (`dbg!`, Debug Symbols, IDE/CLI)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Production incident ও জটিল lifetime/logic bug দ্রুত ধরতে `dbg!`, debug symbols (`-g`),
//!   এবং structured diagnostics ব্যবহার জানা জরুরি।
//!
//! ## Core Concepts:
//! - `dbg!(expr)`: ফাইল নাম, লাইন নম্বর, expression ও value stderr-এ প্রিন্ট করে এবং value-টির
//!   **ownership ফিরিয়ে দেয়** (অর্থাৎ মাঝপথে expression-এ বসিয়ে দেওয়া যায়!)।
//! - `Cargo.toml`-এ `[profile.release] debug = true` দিলে release binary-তেও stack trace ও profiler symbol থাকে।

pub fn compute_discount(price: u64, pct: u64) -> u64 {
    let discount = dbg!(price * pct / 100);
    price.saturating_sub(discount)
}

fn main() {
    let final_price = compute_discount(200, 15);
    println!("Final price: {}", final_price);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_discount() {
        assert_eq!(compute_discount(200, 15), 170);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Production কোডে `dbg!()` কখনো রেখে দেবেন না (`clippy::dbg_macro` দিয়ে CI-তে block করা যায়);
//    প্রোডাকশনে সবসময় `tracing::debug!` ব্যবহার করুন।
