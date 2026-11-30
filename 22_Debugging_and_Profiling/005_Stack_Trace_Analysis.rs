//! # 005: Stack Trace Analysis (স্ট্যাক ট্রেস ও প্যানিক হুক বিশ্লেষণ)
//!
//! ## Core Concepts:
//! - প্রতিটি ফাংশন কল হলে Call Stack-এ একটি **Stack Frame** তৈরি হয়।
//! - Production সার্ভিসে panic হলে `std::panic::set_hook` এবং `std::backtrace::Backtrace::capture()`
//!   ব্যবহার করে JSON/structured log-এ stack trace পাঠানো যায়!

use std::backtrace::Backtrace;

fn level_three(fail: bool) -> Result<(), String> {
    if fail {
        // Panic না করেও যেকোনো জায়গায় runtime call stack ক্যাপচার করা যায়!
        let bt = Backtrace::capture();
        return Err(format!("Failure at level_three. Backtrace status: {:?}", bt.status()));
    }
    Ok(())
}

fn level_two(fail: bool) -> Result<(), String> {
    level_three(fail)
}

fn level_one(fail: bool) -> Result<(), String> {
    level_two(fail)
}

fn main() {
    println!("Result: {:?}", level_one(true));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backtrace_capture() {
        assert!(level_one(false).is_ok());
        assert!(level_one(true).is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `Backtrace::force_capture()` `RUST_BACKTRACE` env var না থাকলেও stack trace নেয়, তবে
//    এটি ব্যয়বহুল (millisecond-level); তাই কেবল rare fatal errors-এ ব্যবহার করুন!
