//! # Test Fixtures and Setup in Rust
//! 
//! এই মডিউলে টেস্টের জন্য কমন সেটআপ, টিয়ারডাউন এবং টেস্ট ফিxture প্যাটার্ন আলোচনা করা হয়েছে।
//!
//! ## Core Concepts:
//! 1. **Setup & Teardown**: টেস্ট শুরু করার আগে স্টেট প্রস্তুত করা এবং টেস্ট শেষে রিসোর্স পরিষ্কার করা (`Drop` ট্রেইট ব্যবহার করে)।
//! 2. **Test Helper Functions**: কমন ডেটা বা অবজেক্ট তৈরি করার জন্য হেল্পার ফাংশন ব্যবহার।

use std::fs;
use std::io::Write;

pub struct TempFileFixture {
    path: String,
}

impl TempFileFixture {
    pub fn new(name: &str, content: &str) -> Self {
        let path = format!("test_{}.tmp", name);
        let mut file = fs::File::create(&path).unwrap();
        file.write_all(content.as_bytes()).unwrap();
        Self { path }
    }

    pub fn path(&self) -> &str {
        &self.path
    }
}

// Drop ট্রেইট ইমপ্লিমেন্ট করার ফলে টেস্ট শেষ হলেই ফাইল স্বয়ংক্রিয়ভাবে ডিলিট হয়ে যাবে (Teardown)
impl Drop for TempFileFixture {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

pub fn count_words(filepath: &str) -> usize {
    let content = fs::read_to_string(filepath).unwrap_or_default();
    content.split_whitespace().count()
}

fn main() {
    println!("=== Test Fixtures Demo ===");
    let fixture = TempFileFixture::new("demo", "Hello Rust FAANG Engineering");
    let count = count_words(fixture.path());
    println!("Word count: {}", count);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_words_with_fixture() {
        // ফিxture তৈরি করা হচ্ছে
        let fixture = TempFileFixture::new("sample", "Rust is lightning fast and memory safe");
        
        let count = count_words(fixture.path());
        assert_eq!(count, 7);
        // ড্রপ মেথড কল হওয়ার মাধ্যমে ফাইলটি স্বয়ংক্রিয়ভাবে রিমুভ হয়ে যাবে
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. **RAII Pattern**: Rust-এ `Drop` ট্রেইট ব্যবহার করে টেস্ট ফিক্সচার ক্লিনআপ (Cleanup) করা অত্যন্ত নিরাপদ এবং মেমোরি লিক রোধ করে।
// 2. **Parallel Tests**: একাধিক টেস্ট একই রিসোর্স (যেমন একই ফাইল বা পোর্ট) ব্যবহার করলে রেস কন্ডিশন হতে পারে, তাই ইউনিক নাম বা আইসোলেশন নিশ্চিত করুন।
