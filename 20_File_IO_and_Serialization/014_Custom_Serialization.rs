//! # 014: Custom Serialization (কাস্টম সিরিয়ালাইজেশন লজিক)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - সেন্সিটিভ ডেটা মাস্কিং (যেমন ক্রেডিট কার্ড নম্বর `****-****-****-1234`),
//!   কাস্টম ডেট-টাইম ফরম্যাটিং (ISO-8601), অথবা লিগ্যাসি প্রোটোকল ট্রাফিকের জন্য
//!   ডিফল্ট `#[derive(Serialize)]` যথেষ্ট হয় না; কাস্টম লজিক লিখতে হয়।

pub struct SensitiveApiKey(pub String);

impl SensitiveApiKey {
    /// সেন্সিটিভ কি মাস্ক করে নিরাপদ স্ট্রিং তৈরি করা
    pub fn to_masked_repr(&self) -> String {
        if self.0.len() > 4 {
            let last_four = &self.0[self.0.len() - 4..];
            format!("sk_live_****{}", last_four)
        } else {
            "****".to_string()
        }
    }
}

fn main() {
    let key = SensitiveApiKey("sk_live_1234567890abcdef".to_string());
    println!("Raw Key Masked for Logging: {}", key.to_masked_repr());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_masking() {
        let key = SensitiveApiKey("my_super_secret_key_9999".to_string());
        assert_eq!(key.to_masked_repr(), "sk_live_****9999");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Security First: প্রোডাকশন লগে পাসওয়ার্ড বা সিক্রেট টোকেন যেন ভুল করেও প্লেইনটেক্সটে প্রিন্ট না হয়,
//    সেজন্য কাস্টম `Debug` ও `Serialize` ট্রেইটে মাস্কিং নিশ্চিত করুন।
