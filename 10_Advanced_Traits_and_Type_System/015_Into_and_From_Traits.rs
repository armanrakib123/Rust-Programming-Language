//! # `From` ও `Into` Traits (`std::convert::{From, Into}`)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এ infallible type conversion-এর standard idiom হলো `From` ও `Into`।
//! - Error handling-এ `?` operator ভেতরে ভেতরে `From::from` কল করে যাতে একটি low-level error
//!   (যেমন `std::io::Error` বা `ParseIntError`) স্বয়ংক্রিয়ভাবে আপনার custom `AppError`-এ রূপান্তরিত হয়।
//!
//! Core Concepts:
//! - নিয়ম: সবসময় **`From` implement করুন**, কখনোই সরাসরি `Into` নয়! কারণ `From<T> for U`
//!   implement করলে standard library blanket impl দ্বারা স্বয়ংক্রিয়ভাবে `Into<U> for T` পাওয়া যায়।
//! - যেকোনো `T` নিজের জন্য `From<T>` এবং `Into<T>` implement করে (Reflexive)।
//! - Fallible conversion (যেখানে error হতে পারে) হলে `TryFrom` ও `TryInto` ব্যবহার করতে হয়।
//!
//! Time & Space Complexity:
//! - সাধারণত `O(1)` zero-cost wrapper move বা `O(N)` যদি string/buffer conversion হয়।

use std::num::ParseIntError;

/// একটি Unified Production Error Enum
#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    InvalidPort(ParseIntError),
    EmptyHost,
}

/// `ParseIntError` থেকে `ConfigError`-এ automatic conversion (`?` operator এটি ব্যবহার করবে)
impl From<ParseIntError> for ConfigError {
    fn from(err: ParseIntError) -> Self {
        ConfigError::InvalidPort(err)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Endpoint {
    pub host: String,
    pub port: u16,
}

impl Endpoint {
    /// Generic `Into<String>` ব্যবহার করায় caller `&str` বা `String` যেকোনোটি দিতে পারবে;
    /// `&str` দিলে clone হবে, কিন্তু owned `String` দিলে zero-copy move হবে!
    pub fn parse<S: Into<String>>(host: S, port_str: &str) -> Result<Self, ConfigError> {
        let host_string = host.into();
        if host_string.trim().is_empty() {
            return Err(ConfigError::EmptyHost);
        }
        // এখানে `?` operator স্বয়ংক্রিয়ভাবে `From<ParseIntError> for ConfigError` কল করে
        let port: u16 = port_str.parse()?;
        Ok(Self {
            host: host_string,
            port,
        })
    }
}

/// একটি Value Object: `Celsius` থেকে `Fahrenheit`-এ infallible রূপান্তর
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Celsius(pub f64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fahrenheit(pub f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

fn main() {
    // `&str` এবং owned `String`—দুটিই `Into<String>` মেটায়
    let ep1 = Endpoint::parse("api.google.com", "443");
    let ep2 = Endpoint::parse(String::from("localhost"), "not_a_port");
    println!("ep1: {:?}", ep1);
    println!("ep2: {:?}", ep2);

    let c = Celsius(100.0);
    // `From` implement করায় `.into()` বিনামূল্যে পাওয়া গেছে
    let f: Fahrenheit = c.into();
    println!("100 C = {:.1} F", f.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_question_mark_uses_from() {
        let err = Endpoint::parse("127.0.0.1", "999999").unwrap_err();
        assert!(matches!(err, ConfigError::InvalidPort(_)));
    }

    #[test]
    fn test_from_and_into_symmetry() {
        let c = Celsius(0.0);
        let f1 = Fahrenheit::from(c);
        let f2: Fahrenheit = c.into();
        assert_eq!(f1, Fahrenheit(32.0));
        assert_eq!(f1, f2);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `From` vs `TryFrom`: `From` কখনো fail বা panic করবে না (Infallible)। যেমন `u16 -> u32`
//    হলো `From`, কিন্তু `i64 -> u32` হলো `TryFrom` কারণ negative বা overflow হতে পারে!
// 2. Ownership Optimization: `fn set_name(name: impl Into<String>)` নিলে caller-এর হাতে
//    আগে থেকেই owned `String` থাকলে কোনো extra allocation ছাড়াই move করা যায়।
