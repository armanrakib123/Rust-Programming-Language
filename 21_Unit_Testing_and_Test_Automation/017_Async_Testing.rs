//! # Async Testing in Rust with Tokio
//! 
//! এই মডিউলে অ্যাসিনক্রোনাস ফাংশন এবং `tokio::test` ব্যবহার করে এসিঙ্ক টেস্ট লেখার পদ্ধতি দেখানো হয়েছে।
//!
//! ## Cargo.toml Dependencies:
//! ```toml
//! [dependencies]
//! tokio = { version = "1.0", features = ["full"] }
//!
//! [dev-dependencies]
//! tokio-test = "0.4"
//! ```
//!
//! ## Core Concepts:
//! 1. **`#[tokio::test]`**: অ্যাসিনক্রোনাস টেস্ট ফাংশন রান করার জন্য টোকিও রানটাইম স্পিন আপ করে।
//! 2. **Awaiting futures**: এসিঙ্ক নেটওয়ার্ক বা ডাটাবেজ কল টেস্ট করা।

use std::time::Duration;

pub async fn fetch_user_data(user_id: u64) -> Result<String, &'static str> {
    // নেটওয়ার্ক লেটেন্সি সিমুলেশন
    tokio::time::sleep(Duration::from_millis(10)).await;
    if user_id == 0 {
        return Err("User not found");
    }
    Ok(format!("User_{}", user_id))
}

#[tokio::main]
async fn main() {
    println!("=== Async Testing Demo ===");
    let result = fetch_user_data(42).await;
    println!("Fetched: {:?}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_fetch_user_success() {
        let result = fetch_user_data(100).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "User_100");
    }

    #[tokio::test]
    async fn test_fetch_user_not_found() {
        let result = fetch_user_data(0).await;
        assert!(result.is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. **Runtime Overhead**: এসিঙ্ক টেস্টের প্রতিটিতে টোকিও রানটাইম তৈরি হতে পারে, তাই উপযুক্ত ফিচার ফ্ল্যাগ ও লাইটওয়েট টেস্ট কনফিগারেশন ব্যবহার করুন।
// 2. **Timeouts**: এসিঙ্ক টেস্টে ডেডলক বা হ্যাং এড়াতে টাইমআউট (`tokio::time::timeout`) ব্যবহার করা বুদ্ধিমানের কাজ।
