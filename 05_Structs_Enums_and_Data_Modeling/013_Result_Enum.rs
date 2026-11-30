//! # 013: `Result<T, E>` Enum (এরর হ্যান্ডলিং ও প্রোপাগেশন)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! Rust-এ `try / catch` exception নেই! এর বদলে আছে `enum Result<T, E> { Ok(T), Err(E) }`।
//! এর ফলে কোনো ফাংশন fail হতে পারে কি না তা তার type signature-ই বলে দেয়—কোনো hidden
//! exception প্রোগ্রাম crash করতে পারে না।
//!
//! ## Core Concepts:
//! - **`#[must_use]`**: `Result` ignore করলে compiler warning দেয়।
//! - **`?` Operator**: `Err(e)` পেলে `From::from(e)` কনভার্সন করে সাথে সাথে ফাংশন থেকে return করে।
//! - **Custom Error Enum**: Production-এ `String` এর বদলে সুনির্দিষ্ট Error Enum তৈরি করলে
//!   caller প্রতিটি error কেস আলাদাভাবে handle (যেমন retry বনাম abort) করতে পারে।

use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
enum ConfigError {
    EmptyInput,
    MissingPort,
    InvalidPort(ParseIntError),
    OutOfRange(u16),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::EmptyInput => write!(f, "Configuration input is empty"),
            ConfigError::MissingPort => write!(f, "Missing port in address"),
            ConfigError::InvalidPort(e) => write!(f, "Invalid port number: {}", e),
            ConfigError::OutOfRange(p) => write!(f, "Port {} is privileged (< 1024)", p),
        }
    }
}

/// `From<ParseIntError>` ইমপ্লিমেন্ট করলে `?` অপারেটর স্বয়ংক্রিয়ভাবে `ParseIntError`-কে `ConfigError`-এ রূপান্তর করে!
impl From<ParseIntError> for ConfigError {
    fn from(err: ParseIntError) -> Self {
        ConfigError::InvalidPort(err)
    }
}

fn parse_service_port(addr: &str) -> Result<u16, ConfigError> {
    let trimmed = addr.trim();
    if trimmed.is_empty() {
        return Err(ConfigError::EmptyInput);
    }
    let (_host, port_str) = trimmed.split_once(':').ok_or(ConfigError::MissingPort)?;
    let port: u16 = port_str.parse()?; // এখানে `?` স্বয়ংক্রিয়ভাবে `From<ParseIntError>` কল করবে!
    if port < 1024 {
        return Err(ConfigError::OutOfRange(port));
    }
    Ok(port)
}

fn main() {
    println!("=== 013: Result<T, E> Enum ===");
    let inputs = ["api.internal:8080", "api.internal:80", "bad_addr", "host:abc", ""];

    for inp in inputs {
        match parse_service_port(inp) {
            Ok(port) => println!("'{}' -> Valid port: {}", inp, port),
            Err(e) => println!("'{}' -> Error: {}", inp, e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_port() {
        assert_eq!(parse_service_port("localhost:8443"), Ok(8443));
    }

    #[test]
    fn test_error_variants() {
        assert_eq!(parse_service_port("  "), Err(ConfigError::EmptyInput));
        assert_eq!(parse_service_port("localhost"), Err(ConfigError::MissingPort));
        assert_eq!(parse_service_port("localhost:80"), Err(ConfigError::OutOfRange(80)));
        assert!(matches!(
            parse_service_port("localhost:xyz"),
            Err(ConfigError::InvalidPort(_))
        ));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `panic!` vs `Result`: Recoverable errors (network timeout, bad user input, missing file)-এ
//    সর্বদা `Result` ব্যবহার করুন। কেবল unrecoverable invariant violation / bug-এর ক্ষেত্রেই `panic!`।
// 2. Production crates: অ্যাপ্লিকেশনের জন্য `anyhow` এবং লাইব্রেরির কাস্টম Error enum-এর boilerplate
//    কমাতে `thiserror` crate ব্যবহার করা হয় (যা উপরের `Display` + `From` নিজেই লিখে দেয়)।
