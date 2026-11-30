//! # Error Context - `std` Rust-এ লেজি কনটেক্সট অ্যাট্যাচমেন্ট প্যাটার্ন
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! শুধু `"No such file or directory (os error 2)"` মেসেজ দেখে প্রোডাকশনে কখনোই বোঝা যায় না
//! কোন ফাইলটি (`users.json` নাকি `tls_cert.pem`) মিসিং ছিল! এররে **Contextual Information**
//! (যেমন `user_id`, `file_path`, `request_id`) যোগ করা Observability এবং MTTR (Mean Time To Resolution)
//! কমানোর জন্য অপরিহার্য।
//!
//! ## Core Concepts:
//! 1. **Extension Trait Pattern**: নিজের একটি `ErrorContext<T, E>` ট্রেইট লিখে `Result<T, E>` এবং
//!    `Option<T>`-এ `.context(...)` ও `.with_context(|| ...)` মেথড যোগ করা (ঠিক যেভাবে `anyhow` কাজ করে!)।
//! 2. **Lazy Evaluation**: `with_context(|| ...)` ক্লোজার কেবল `Err` হলেই রান হয়—তাই হ্যাপি পাথে
//!    Zero Heap Allocation!

use std::error::Error;
use std::fmt;
use std::fs;

/// একটি জেনেরিক কন্টেক্সট র্যাপার এরর যা মূল এররকে `source` হিসেবে সংরক্ষণ করে।
#[derive(Debug)]
pub struct ContextError {
    context: String,
    source: Box<dyn Error + Send + Sync + 'static>,
}

impl fmt::Display for ContextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.context)
    }
}

impl Error for ContextError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.source.as_ref())
    }
}

/// Extension Trait: যেকোনো `Result<T, E>`-এ `.context()` এবং `.with_context()` যোগ করার জন্য।
pub trait ResultContextExt<T> {
    fn context(self, msg: &'static str) -> Result<T, ContextError>;
    fn with_context<F, S>(self, f: F) -> Result<T, ContextError>
    where
        F: FnOnce() -> S,
        S: Into<String>;
}

impl<T, E> ResultContextExt<T> for Result<T, E>
where
    E: Error + Send + Sync + 'static,
{
    fn context(self, msg: &'static str) -> Result<T, ContextError> {
        self.map_err(|err| ContextError {
            context: msg.to_string(),
            source: Box::new(err),
        })
    }

    fn with_context<F, S>(self, f: F) -> Result<T, ContextError>
    where
        F: FnOnce() -> S,
        S: Into<String>,
    {
        self.map_err(|err| ContextError {
            context: f().into(),
            source: Box::new(err),
        })
    }
}

/// কনটেক্সটসহ একাধিক লেয়ারের ফাংশন কল
fn parse_config_timeout(path: &str) -> Result<u64, ContextError> {
    let raw = fs::read_to_string(path)
        .with_context(|| format!("টাইমআউট কনফিগ ফাইল '{}' পড়া যায়নি", path))?;

    let timeout: u64 = raw
        .trim()
        .parse()
        .with_context(|| format!("ফাইল '{}'-এ থাকা মান '{}' বৈধ সংখ্যা নয়", path, raw.trim()))?;

    Ok(timeout)
}

fn initialize_client(path: &str) -> Result<u64, ContextError> {
    parse_config_timeout(path).context("HTTP ক্লায়েন্ট ইনিশিয়ালাইজ করতে ব্যর্থ")
}

fn print_full_context_chain(err: &dyn Error) {
    println!("Error: {}", err);
    let mut src = err.source();
    while let Some(cause) = src {
        println!("  -> Caused by: {}", cause);
        src = cause.source();
    }
}

fn main() {
    println!("=== std-এ Error Context Extension Trait ডেমো ===");

    if let Err(err) = initialize_client("/tmp/non_existent_timeout_999.txt") {
        print_full_context_chain(&err);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lazy_with_context_not_called_on_ok() {
        let mut called = false;
        let ok_res: Result<i32, std::io::Error> = Ok(42);
        let wrapped = ok_res.with_context(|| {
            called = true;
            "should not run"
        });
        assert_eq!(wrapped.unwrap(), 42);
        assert!(!called, "Ok পাথে with_context ক্লোজার কখনোই চলা উচিত নয়!");
    }

    #[test]
    fn test_context_chain_preservation() {
        let err = initialize_client("missing_abc_xyz.cfg").unwrap_err();
        assert_eq!(err.to_string(), "HTTP ক্লায়েন্ট ইনিশিয়ালাইজ করতে ব্যর্থ");
        let lvl1 = err.source().unwrap();
        assert!(lvl1.to_string().contains("missing_abc_xyz.cfg"));
        let lvl2 = lvl1.source().unwrap();
        assert!(lvl2.is::<std::io::Error>());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. Extension Trait প্যাটার্ন (`ResultContextExt`) Rust ইকোসিস্টেমে অত্যন্ত জনপ্রিয়; স্ট্যান্ডার্ড
//    টাইপে নিজের হেল্পার মেথড যোগ করতে ইন্টারভিউতে এটি ব্যবহার করলে সিনিয়র ইঞ্জিনিয়াররা মুগ্ধ হন।
// ২. ভুল করেও `context(format!(...))` প্যাটার্ন বানাবেন না—`context` কেবল `&'static str` নেবে,
//    আর ডাইনামিক ফরম্যাটিংয়ের জন্য `with_context(|| format!(...))` বাধ্যতামূলক করুন যাতে
//    Happy Path-এ Zero Allocation নিশ্চিত থাকে।
