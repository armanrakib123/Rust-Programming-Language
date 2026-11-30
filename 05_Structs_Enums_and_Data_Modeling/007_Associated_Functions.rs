//! # 007: Associated Functions (অ্যাসোসিয়েটেড ফাংশন ও কনস্ট্রাক্টর কনভেনশন)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! `impl` ব্লকের ভেতরে যেসব ফাংশন প্রথম parameter হিসেবে `self` নেয় না, তাদের **Associated Functions**
//! বলে (অন্য ভাষায় static method)। Rust-এ `new` কোনো keyword নয়—এটি কেবল একটি associated function!
//! এছাড়া Named Constructors (`from_env`, `with_capacity`, `parse`) কীভাবে API কে আরও স্পষ্ট করে তা জানা জরুরি।
//!
//! ## Core Concepts:
//! - কল করার সিনট্যাক্স: `Type::function_name(...)` (যেমন `Vec::with_capacity(10)` বা `String::from(...)`)।
//! - Method বনাম Associated Function: একই নামে থাকলে `Type::method(&instance)` (UFCS) দিয়েও কল করা যায়।
//! - `Self` alias: `impl` ব্লকের ভেতর `Self` মানে সেই struct type-টিরই নাম।

#[derive(Debug, PartialEq)]
struct ConnectionPoolConfig {
    url: String,
    min_idle: usize,
    max_size: usize,
}

impl ConnectionPoolConfig {
    /// প্রচলিত primary constructor: `new`
    fn new(url: &str) -> Self {
        Self {
            url: url.to_string(),
            min_idle: 2,
            max_size: 16,
        }
    }

    /// Named Constructor: কাস্টম সাইজ সহ তৈরি (Python/Java-র method overloading না থাকায় এটিই Rust-এর পথ!)
    fn with_bounds(url: &str, min_idle: usize, max_size: usize) -> Result<Self, &'static str> {
        if min_idle > max_size || max_size == 0 {
            return Err("Invalid pool bounds: require 0 < max_size and min_idle <= max_size");
        }
        Ok(Self {
            url: url.to_string(),
            min_idle,
            max_size,
        })
    }

    /// Factory associated function: Test বা Local environment-এর জন্য
    fn localhost_default(port: u16) -> Self {
        Self::new(&format!("postgres://127.0.0.1:{}/dev", port))
    }

    /// Regular method (তুলনার জন্য)
    fn summary(&self) -> String {
        format!("{} [min={}, max={}]", self.url, self.min_idle, self.max_size)
    }
}

fn main() {
    println!("=== 007: Associated Functions ===");

    let default_pool = ConnectionPoolConfig::new("postgres://prod-db:5432/app");
    let local_pool = ConnectionPoolConfig::localhost_default(5432);
    let custom_pool = ConnectionPoolConfig::with_bounds("postgres://replica:5432/app", 5, 50)
        .expect("Valid bounds");

    println!("Default: {}", default_pool.summary());
    println!("Local  : {}", local_pool.summary());
    // UFCS (Universal Function Call Syntax): method-কেও Type::method(&obj) ভাবে ডাকা যায়
    println!("Custom : {}", ConnectionPoolConfig::summary(&custom_pool));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_associated_constructors() {
        let cfg = ConnectionPoolConfig::localhost_default(5433);
        assert_eq!(cfg.url, "postgres://127.0.0.1:5433/dev");
        assert_eq!(cfg.max_size, 16);
    }

    #[test]
    fn test_with_bounds_validation() {
        assert!(ConnectionPoolConfig::with_bounds("db", 10, 5).is_err());
        assert!(ConnectionPoolConfig::with_bounds("db", 0, 0).is_err());
        assert!(ConnectionPoolConfig::with_bounds("db", 2, 10).is_ok());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Rust-এ Function/Constructor Overloading নেই। তাই একই কাজের ভিন্ন ভিন্ন input-এর জন্য
//    `new()`, `with_capacity()`, `from_bytes()`-এর মতো স্পষ্ট named associated functions ব্যবহার করুন।
// 2. `Box::into_raw(b)` বা `Arc::clone(&a)`-কে method-এর বদলে Associated Function হিসেবে ডিজাইন
//    করা হয়েছে যাতে inner type `T`-এর কোনো `.clone()` বা `.into_raw()` method-এর সাথে নাম সংঘর্ষ না হয়!
