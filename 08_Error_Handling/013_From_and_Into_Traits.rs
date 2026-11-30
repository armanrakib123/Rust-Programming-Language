//! # `From` and `Into` Traits - Rust-এর টাইপ রূপান্তর ও এরর কনভার্সনের ইঞ্জিন
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! Rust-এ `From<T>` ইমপ্লিমেন্ট করলে আপনি বিনামূল্যে (Blanket Implementation-এর মাধ্যমে)
//! `Into<U>` ট্রেইট পেয়ে যান! এটি কেবল এরর কনভার্সন (`?` অপারেটর)-এই নয়, বরং ফ্লেক্সিবল
//! API ডিজাইন (`impl Into<String>`, `impl Into<AppError>`) এবং Zero-overhead type conversion-এ ব্যবহৃত হয়।
//!
//! ## Core Concepts:
//! 1. **Blanket Impl**: স্ট্যান্ডার্ড লাইব্রেরিতে লেখা আছে:
//!    `impl<T, U> Into<U> for T where U: From<T>`।
//!    তাই নিজের টাইপের জন্য সর্বদা `From` ইমপ্লিমেন্ট করুন, সরাসরি `Into` নয়!
//! 2. **Infallible (`From`/`Into`) vs Fallible (`TryFrom`/`TryInto`)**:
//!    যে রূপান্তর কখনো ব্যর্থ হয় না তা `From`, আর যা ব্যর্থ হতে পারে তা `TryFrom` (যা `Result` ফেরত দেয়)।
//! 3. **Orphan Rule**: আপনি অন্য ক্রেটের টাইপের ওপর অন্য ক্রেটের `From` ইমপ্লিমেন্ট করতে পারবেন না।

use std::convert::TryFrom;
use std::fmt;

/// একটি ইউজার আইডি নিউ-টাইপ প্যাটার্ন
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NonZeroUserId(u64);

#[derive(Debug, PartialEq)]
enum AppError {
    InvalidUserId(u64),
    IoMessage(String),
    FormatFailed,
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::InvalidUserId(id) => write!(f, "অবৈধ ইউজার আইডি: {} (0 হতে পারে না)", id),
            AppError::IoMessage(m) => write!(f, "I/O ত্রুটি: {}", m),
            AppError::FormatFailed => write!(f, "ফরম্যাটিং ত্রুটি"),
        }
    }
}

impl std::error::Error for AppError {}

/// `TryFrom<u64>`: যেহেতু `0` থেকে `NonZeroUserId` তৈরি করা ব্যর্থ হতে পারে, তাই `TryFrom`।
impl TryFrom<u64> for NonZeroUserId {
    type Error = AppError;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        if value == 0 {
            Err(AppError::InvalidUserId(value))
        } else {
            Ok(NonZeroUserId(value))
        }
    }
}

/// `From<std::io::Error>` ইমপ্লিমেন্ট করার ফলে স্বয়ংক্রিয়ভাবে `Into<AppError>` পাওয়া যায়।
impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        AppError::IoMessage(err.to_string())
    }
}

impl From<fmt::Error> for AppError {
    fn from(_: fmt::Error) -> Self {
        AppError::FormatFailed
    }
}

/// ফাংশন প্যারামিটারে `impl Into<String>` গ্রহণ করলে কলার `&str` বা `String` যেকোনোটি পাঠাতে পারে।
fn log_event(message: impl Into<String>) {
    let owned_msg: String = message.into();
    println!("[EVENT LOG] {}", owned_msg);
}

/// `TryInto` ও `?` একত্রে ব্যবহার করে ফাংশন লেখা।
fn register_session(raw_id: u64) -> Result<String, AppError> {
    // u64::try_into() স্বয়ংক্রিয়ভাবে TryFrom<u64> ব্যবহার করে
    let user_id: NonZeroUserId = raw_id.try_into()?;
    // কৃত্রিমভাবে fmt::Write ব্যবহার করে From<fmt::Error> দেখানো
    let mut out = String::new();
    fmt::write(&mut out, format_args!("SESSION_USER_{}", user_id.0))?;
    Ok(out)
}

fn main() {
    println!("=== From, Into, TryFrom & TryInto ডেমো ===");

    // ১. impl Into<String> ফ্লেক্সিবিলিটি
    log_event("স্ট্যাটিক &str মেসেজ"); // কোনো অতিরিক্ত .to_string() কল করতে হলো না
    log_event(format!("ডাইনামিক String: {}", 42));

    // ২. From এবং স্বয়ংক্রিয় Into
    let io_err = std::io::Error::new(std::io::ErrorKind::TimedOut, "কানেকশন টাইমআউট");
    let app_err_via_from = AppError::from(io_err);
    println!("From দ্বারা কনভার্টেড: {}", app_err_via_from);

    let io_err_2 = std::io::Error::new(std::io::ErrorKind::NotFound, "ফাইল নেই");
    let app_err_via_into: AppError = io_err_2.into(); // Blanket impl!
    println!("Into দ্বারা কনভার্টেড: {}", app_err_via_into);

    // ৩. TryFrom / TryInto পরীক্ষা
    println!("সেশন (id=7): {:?}", register_session(7));
    println!("সেশন (id=0): {:?}", register_session(0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_try_from_user_id() {
        assert_eq!(NonZeroUserId::try_from(10), Ok(NonZeroUserId(10)));
        assert_eq!(NonZeroUserId::try_from(0), Err(AppError::InvalidUserId(0)));
    }

    #[test]
    fn test_blanket_into_from_io_error() {
        let io_err = std::io::Error::new(std::io::ErrorKind::Other, "disk full");
        let converted: AppError = io_err.into();
        assert!(matches!(converted, AppError::IoMessage(_)));
    }

    #[test]
    fn test_register_session() {
        assert_eq!(register_session(42), Ok(String::from("SESSION_USER_42")));
        assert_eq!(register_session(0), Err(AppError::InvalidUserId(0)));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. প্রশ্ন: "আপনি কি `From` ইমপ্লিমেন্ট করবেন নাকি `Into`?"
//    উত্তর: সর্বদা `From` ইমপ্লিমেন্ট করবেন (যদি না খুব পুরোনো Rust বা Orphan rule-এর বিশেষ ব্যতিক্রম হয়),
//    কারণ `From<T> for U` স্বয়ংক্রিয়ভাবে `Into<U> for T` দিয়ে দেয়, কিন্তু উল্টোটা সত্য নয়!
// ২. সংখ্যার ক্ষেত্রে কখনোই lossy cast (`as i32`) করবেন না; এর বদলে `i32::try_from(val)` ব্যবহার করুন
//    যাতে মান রেঞ্জের বাইরে গেলে নিরাপদ এরর ধরা যায়।
// ৩. প্রতিটি টাইপের জন্য `impl<T> From<T> for T` (Identity conversion) স্ট্যান্ডার্ড লাইব্রেরিতে বিল্ট-ইন।
