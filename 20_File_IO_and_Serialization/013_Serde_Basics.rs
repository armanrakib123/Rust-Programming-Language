//! # 013: Serde Basics (Serde ফ্রেমওয়ার্কের মূল ধারণা)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Serde (Serialize-Deserialize) হলো Rust ইকোসিস্টেমের সবচেয়ে জনপ্রিয় ও অপ্টিমাইজড ফ্রেমওয়ার্ক।
//! - এটি ডেটা স্ট্রাকচার এবং ডেটা ফরম্যাটকে একে অপরের থেকে আলাদা করে (Decoupled Data Architecture)।
//!
//! ## Core Architecture:
//! - `Serializer` ও `Deserializer` ট্রেইট: ফরম্যাট স্পেসিফিক (JSON, Bincode, YAML)।
//! - `Serialize` ও `Deserialize` ট্রেইট: ডেটা মডেল স্পেসিফিক (আপনার স্ট্রাক্ট বা ইনাম)।

use std::fmt;

/// Serde-র Visitor প্যাটার্নের একটি কনসেপচুয়াল মডেল
pub trait MinimalVisitor {
    type Value;
    fn visit_u64(&self, v: u64) -> Self::Value;
    fn visit_str(&self, v: &str) -> Self::Value;
}

pub struct StringVisitor;
impl MinimalVisitor for StringVisitor {
    type Value = String;
    fn visit_u64(&self, v: u64) -> Self::Value { format!("Number({})", v) }
    fn visit_str(&self, v: &str) -> Self::Value { format!("String(\"{}\")", v) }
}

fn main() {
    let visitor = StringVisitor;
    println!("Visitor result 1: {}", visitor.visit_u64(42));
    println!("Visitor result 2: {}", visitor.visit_str("FAANG Rust"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_visitor() {
        let v = StringVisitor;
        assert_eq!(v.visit_u64(10), "Number(10)");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Serde Zero-Copy: `#[serde(borrow)]` অ্যাট্রিবিউট ব্যবহার করে স্ট্রিং কপি না করেই
//    সরাসরি ইনপুট বাফার থেকে `&'a str` হিসেবে রেফারেন্স ধরে রাখা যায়।
