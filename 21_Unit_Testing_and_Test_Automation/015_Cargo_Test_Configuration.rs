//! # Cargo Test Configuration & Custom Harness
//! 
//! এই মডিউলে `Cargo.toml`-এ টেস্ট কনফিগারেশন, থ্রেডিং কন্ট্রোল এবং কাস্টম টেস্ট হারনেস (Custom Test Harness) কনফিগার করা শেখানো হয়েছে।
//!
//! ## Cargo.toml Configuration:
//! ```toml
//! [[test]]
//! name = "integration_tests"
//! harness = false # ডিফল্ট টেস্ট হারনেস ডিজাবল করে কাস্টম মেইন ব্যবহার করা
//! ```
//!
//! ## Core Concepts:
//! 1. **`--test-threads`**: টেস্টগুলো সিরিয়ালি বা প্যারাレル রান করার জন্য (`cargo test -- --test-threads=1`)।
//! 2. **Custom Test Harness**: নিজস্ব টেস্ট রানার লজিক ইমপ্লিমেন্ট করা।

pub fn heavy_resource_task() -> bool {
    true
}

fn main() {
    println!("=== Cargo Test Configuration Demo ===");
    println!("Run with: cargo test -- --test-threads=1");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_heavy_task() {
        assert!(heavy_resource_task());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. **Thread Contention**: শেয়ার্ড গ্লোবাল স্টেট বা ডাটাবেজ থাকলে প্যারালাল টেস্টের কারণে ফেইল করতে পারে; সেক্ষেত্রে `--test-threads=1` ব্যবহার করা হয়।
// 2. **Environment Variables**: টেস্ট এক্সিকিউশনের সময় এনভায়রনমেন্ট ভেরিয়েবল সেট রাখতে `cargo test` এর আগে ভেরিয়েবল পাস করা যায়।
