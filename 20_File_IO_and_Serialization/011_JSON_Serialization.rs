//! # 011: JSON Serialization (Serde দিয়ে JSON সিরিয়ালাইজেশন)
//!
//! ## Cargo.toml Dependencies:
//! ```toml
//! [dependencies]
//! serde = { version = "1.0", features = ["derive"] }
//! serde_json = "1.0"
//! ```
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - RESTful APIs, মাইক্রোসার্ভিস ডেটা এক্সচেঞ্জ এবং কনফিগারেশন হ্যান্ডলিংয়ে JSON ডি-ফ্যাক্টো স্ট্যান্ডার্ড।
//! - Rust-এর `serde` লাইব্রেরি জিরো-ওভারহেড কোড জেনারেশন (Compile-time macros) দিয়ে অত্যন্ত দ্রুত JSON সিরিয়ালাইজ করে।

use std::collections::HashMap;

/*
// === Real Serde Usage (Cargo প্রজেক্টে চালান) ===
use serde::Serialize;

#[derive(Serialize, Debug)]
pub struct UserProfile {
    pub id: u64,
    pub username: String,
    pub is_active: bool,
    pub roles: Vec<String>,
    pub metadata: HashMap<String, String>,
}
*/

// Standalone Demonstration: JSON সিরিয়ালাইজার আর্কিটেকচার
#[derive(Debug)]
pub struct MockJsonSerializer;

impl MockJsonSerializer {
    pub fn to_string_key_val(key: &str, val: &str) -> String {
        format!("{{\"{}\": \"{}\"}}", key, val.replace('"', "\\\""))
    }

    pub fn to_array(items: &[&str]) -> String {
        let escaped: Vec<String> = items.iter().map(|s| format!("\"{}\"", s)).collect();
        format!("[{}]", escaped.join(", "))
    }
}

fn main() {
    println!("=== JSON Serialization Concepts ===");
    let json_obj = MockJsonSerializer::to_string_key_val("engineer", "Google FAANG");
    println!("Serialized Object: {}", json_obj);

    let json_arr = MockJsonSerializer::to_array(&["Rust", "Go", "C++"]);
    println!("Serialized Array: {}", json_arr);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_json_serialization() {
        let json = MockJsonSerializer::to_string_key_val("status", "success");
        assert_eq!(json, "{\"status\": \"success\"}");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `serde_json::to_vec(&data)` বনাম `serde_json::to_string(&data)`: নেটওয়ার্কে পাঠানোর জন্য
//    `to_vec` ব্যবহার করুন; কারণ এতে অতিরিক্ত UTF-8 স্ট্রিং ভ্যালিডেশনের সময় বেঁচে যায়।
