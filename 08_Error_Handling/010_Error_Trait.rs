//! # `std::error::Error` Trait - Rust এরর ইকোসিস্টেমের সার্বজনীন চুক্তি
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! `std::error::Error` ট্রেইট হলো Rust-এর সমস্ত এরর টাইপের সাধারণ ইন্টারফেস। এটি ইমপ্লিমেন্ট
//! করলে আপনার কাস্টম এরর যেকোনো থার্ড-পার্টি লাইব্রেরি (`anyhow`, `thiserror`, `tracing`, `axum`)
//! এবং স্ট্যান্ডার্ড লাইব্রেরির `Box<dyn Error + Send + Sync>`-এর সাথে নির্বিঘ্নে কাজ করতে পারে।
//!
//! ## Core Concepts:
//! 1. **Supertraits**: `pub trait Error: Debug + Display` — অর্থাৎ `Error` ইমপ্লিমেন্ট করার
//!    আগে অবশ্যই `Debug` (ডেভেলপারের জন্য `{:?}`) ও `Display` (ইউজারের জন্য `{}`) থাকতে হবে।
//! 2. **Optional `source()` Method**: মূল কারণ (Underlying cause) চেইন করার জন্য `Option<&(dyn Error + 'static)>` রিটার্ন করে।
//! 3. **Type Erasure (`Box<dyn Error + Send + Sync>`)**: ভিন্ন ভিন্ন এরর টাইপকে একটি সাধারণ
//!    টাইপ হিসেবে রিটার্ন বা স্টোর করার জন্য, বিশেষ করে মাল্টি-থ্রেডেড Async সিস্টেমে (`Send + Sync`)।

use std::error::Error;
use std::fmt;
use std::fs;
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigReadError {
    Io(std::io::Error),
    InvalidNumber(ParseIntError),
}

impl fmt::Display for ConfigReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigReadError::Io(e) => write!(f, "ফাইল পড়া যায়নি: {}", e),
            ConfigReadError::InvalidNumber(e) => write!(f, "কনফিগে অবৈধ সংখ্যা: {}", e),
        }
    }
}

/// `std::error::Error` ইমপ্লিমেন্টেশন এবং `source()` মেথড ওভাররাইড।
impl Error for ConfigReadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ConfigReadError::Io(e) => Some(e),
            ConfigReadError::InvalidNumber(e) => Some(e),
        }
    }
}

impl From<std::io::Error> for ConfigReadError {
    fn from(e: std::io::Error) -> Self {
        ConfigReadError::Io(e)
    }
}

impl From<ParseIntError> for ConfigReadError {
    fn from(e: ParseIntError) -> Self {
        ConfigReadError::InvalidNumber(e)
    }
}

fn read_port_from_str(content: &str) -> Result<u16, ConfigReadError> {
    let port: u16 = content.trim().parse()?;
    Ok(port)
}

/// Type Erasure উদাহরণ: `Box<dyn Error + Send + Sync>` রিটার্ন করা।
/// বিভিন্ন টাইপের এরর (IO error, Parse error, String error) একসাথে একই ফাংশন থেকে ফেরত দেওয়া যায়।
fn load_dynamic_config(path: &str, simulate_parse: bool) -> Result<u16, Box<dyn Error + Send + Sync>> {
    if simulate_parse {
        let port = read_port_from_str("not_a_port")?;
        return Ok(port);
    }
    let text = fs::read_to_string(path)?;
    let port: u16 = text.trim().parse()?;
    Ok(port)
}

/// ডাউনকাস্টিং (`downcast_ref`): টাইপ-ইরেজড `dyn Error` থেকে আসল কংক্রিট টাইপ পুনরুদ্ধার।
fn inspect_erased_error(err: &(dyn Error + 'static)) {
    if let Some(cfg_err) = err.downcast_ref::<ConfigReadError>() {
        println!("ডাউনকাস্ট সফল! এটি একটি ConfigReadError: {}", cfg_err);
    } else if let Some(io_err) = err.downcast_ref::<std::io::Error>() {
        println!("ডাউনকাস্ট সফল! এটি একটি std::io::Error (kind={:?})", io_err.kind());
    } else {
        println!("অন্যান্য এরর টাইপ: {}", err);
    }
}

fn main() {
    println!("=== std::error::Error Trait ডেমো ===");

    // ১. ConfigReadError এবং এর source() পরীক্ষা
    let err1 = read_port_from_str("abc").unwrap_err();
    println!("Display: {}", err1);
    println!("Debug: {:?}", err1);
    println!("Source: {:?}", err1.source());

    // ২. Type-erased Box<dyn Error + Send + Sync> এবং ডাউনকাস্টিং
    if let Err(boxed_err) = load_dynamic_config("missing_file_xyz.txt", false) {
        inspect_erased_error(boxed_err.as_ref());
    }
    if let Err(boxed_err) = load_dynamic_config("ignored", true) {
        inspect_erased_error(boxed_err.as_ref());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_trait_source() {
        let err = read_port_from_str("xyz").unwrap_err();
        assert!(err.source().is_some());
        assert!(err.source().unwrap().is::<ParseIntError>());
    }

    #[test]
    fn test_downcast_from_boxed_error() {
        let err = load_dynamic_config("non_existent_12345.cfg", false).unwrap_err();
        assert!(err.downcast_ref::<std::io::Error>().is_some());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. কেন মাল্টি-থ্রেডেড বা `tokio` Async কোডে `Box<dyn Error>`-এর বদলে `Box<dyn Error + Send + Sync>`
//    লাগে? উত্তর: কারণ `tokio` টাস্কগুলো এক থ্রেড থেকে অন্য থ্রেডে মুভ হতে পারে, তাই এরর টাইপটিও
//    অবশ্যই `Send + Sync` হতে হবে!
// ২. `impl From<E> for Box<dyn Error>` স্ট্যান্ডার্ড লাইব্রেরিতে আগে থেকেই আছে—যে কোনো `E: Error`
//    টাইপকে সরাসরি `?` দিয়ে `Box<dyn Error>`-এ কনভার্ট করা যায়।
// ৩. `Error::downcast_ref` তখনই কাজ করে যখন এররটি `'static` হয় (`Any` trait-এর শর্ত)।
