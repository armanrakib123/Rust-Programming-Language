//! # Unrecoverable Errors - অপরিবর্তনীয় ত্রুটি এবং প্রোগ্রামের সুরক্ষা
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! সিস্টেম প্রোগ্রামিংয়ে দুটি স্পষ্ট ক্যাটাগরির ত্রুটি থাকে:
//! - **Recoverable Errors (`Result<T, E>`)**: ফাইল না পাওয়া, নেটওয়ার্ক ডিসকানেক্ট, ইউজারের ভুল ইনপুট।
//! - **Unrecoverable Errors (`panic!`)**: প্রোগ্রামের নিজস্ব লজিকে বাগ (Logic Bug), মেমরি বা নিরাপত্তা
//!   সংক্রান্ত অনুমান (Security Invariant) ভেঙে যাওয়া, বা শুরুর ক্রিটিক্যাল কনফিগারেশন অনুপস্থিত থাকা।
//!
//! ## Core Concepts:
//! 1. **Fail-Fast Principle**: কোনো অসঙ্গত অবস্থায় প্রোগ্রাম চালিয়ে গেলে ডেটাবেস করাপ্ট হতে পারে।
//!    তাই অসঙ্গত অবস্থা শনাক্ত হওয়া মাত্রই `panic!` করা উত্তম।
//! 2. **Bounds Checking**: Rust-এ স্লাইস/ভেক্টর ইনডেক্সিং স্বয়ংক্রিয়ভাবে প্যানিক করে যাতে
//!    Heartbleed-এর মতো out-of-bounds read vulnerability না ঘটে।
//! 3. **Integer Overflow**: Debug মোডে Rust overflow হলে প্যানিক করে; Release মোডে two's complement
//!    wrap করে। ক্রিটিক্যাল কোডে `checked_*` বা explicit panic ব্যবহার করা উচিত।

/// একটি ক্রিটিক্যাল সিস্টেম কনফিগারেশন যাচাই করার উদাহরণ।
/// এনক্রিপশন কী-এর দৈর্ঘ্য সঠিক না হলে সার্ভিস চালু করা নিরাপদ নয়—এটি একটি Unrecoverable Error।
struct CryptoConfig {
    key: Vec<u8>,
}

impl CryptoConfig {
    /// নতুন কনফিগারেশন তৈরি করে; কী-এর দৈর্ঘ্য ৩২ বাইট (256-bit) না হলে প্যানিক করে।
    fn new_strict(key: Vec<u8>) -> Self {
        if key.len() != 32 {
            panic!(
                "Security Invariant Violation: 256-bit AES-এর জন্য ৩২ বাইট কী আবশ্যক, পাওয়া গেছে {} বাইট",
                key.len()
            );
        }
        Self { key }
    }

    fn key_len(&self) -> usize {
        self.key.len()
    }
}

/// আর্থিক হিসাব বা মেমরি অ্যালোকেশনে Integer Overflow আটকানো।
/// Overflow হলে silent wrap-around-এর বদলে explicit unrecoverable error ট্রিগার করা নিরাপদ।
fn calculate_buffer_bytes(element_count: usize, element_size: usize) -> usize {
    element_count
        .checked_mul(element_size)
        .expect("Critical Arithmetic Overflow: বাফার সাইজ usize সীমা অতিক্রম করেছে!")
}

/// প্রোটোকল স্টেট মেশিনের একটি অসম্ভব অবস্থা (`unreachable!`)।
/// যদি কোনো কোড-পাথ তাত্ত্বিকভাবে পৌঁছানো অসম্ভব হয়, কিন্তু কোনো বাগের কারণে পৌঁছে যায়,
/// তখন `unreachable!` স্পষ্টভাবে প্রোগ্রাম থামিয়ে দেয়।
fn parse_binary_flag(bit: u8) -> bool {
    let masked = bit & 1; // বিটমাস্ক করার ফলে মান কেবল 0 বা 1 হতে পারে
    match masked {
        0 => false,
        1 => true,
        _ => unreachable!("বিটমাস্ক (bit & 1) কখনোই 0 বা 1-এর বাইরে মান দিতে পারে না"),
    }
}

fn main() {
    println!("=== Unrecoverable Errors ডেমো ===");

    // ১. সঠিক ৩২-বাইট কী দিয়ে CryptoConfig তৈরি
    let valid_key = vec![0xAB; 32];
    let config = CryptoConfig::new_strict(valid_key);
    println!("নিরাপদ ক্রিপ্টো কনফিগ লোড হয়েছে (Key size: {} bytes)", config.key_len());

    // ২. Overflow-সুরক্ষিত বাফার সাইজ হিসাব
    let bytes = calculate_buffer_bytes(1024, 64);
    println!("প্রয়োজনীয় বাফার: {} bytes", bytes);

    // ৩. বাইনারি ফ্ল্যাগ পার্সিং
    println!("ফ্ল্যাগ 0b101 => {}", parse_binary_flag(0b101));
    println!("ফ্ল্যাগ 0b100 => {}", parse_binary_flag(0b100));

    // নিচের লাইনটি আনকমেন্ট করলে Unrecoverable Error (panic!) ঘটবে:
    // let _bad_bytes = calculate_buffer_bytes(usize::MAX, 2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_crypto_config() {
        let cfg = CryptoConfig::new_strict(vec![1; 32]);
        assert_eq!(cfg.key_len(), 32);
    }

    #[test]
    #[should_panic(expected = "Security Invariant Violation")]
    fn test_invalid_crypto_config_panics() {
        let _ = CryptoConfig::new_strict(vec![1; 16]);
    }

    #[test]
    #[should_panic(expected = "Critical Arithmetic Overflow")]
    fn test_buffer_overflow_panics() {
        let _ = calculate_buffer_bytes(usize::MAX, 4);
    }

    #[test]
    fn test_binary_flag() {
        assert!(parse_binary_flag(3));
        assert!(!parse_binary_flag(2));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. "কখন panic করবেন আর কখন Result ফেরত দেবেন?" — এটি Rust সিস্টেম ডিজাইন ইন্টারভিউর ক্লাসিক প্রশ্ন।
//    উত্তর: যখন কলিং কোডের ত্রুটিটি ঠিক করার বা বিকল্প পথ নেওয়ার ক্ষমতা থাকে তখন `Result`, আর যখন
//    কলারের API contract ভঙ্গ হয়েছে বা অভ্যন্তরীণ বাগ ঘটেছে তখন `panic!`।
// ২. `unsafe` কোডে কখনোই `panic!` হওয়ার সুযোগ রেখে কোনো ডেটা অর্ধ-পরিবর্তিত (partially mutated) অবস্থায়
//    রাখা উচিত নয়; একে **Panic Safety (Exception Safety)** বলে।
// ৩. Release বিল্ডে integer overflow প্যানিক করে না (wrap হয়)। তাই নিরাপত্তা-সংবেদনশীল কোডে সবসময়
//    `checked_add`/`checked_mul` ব্যবহার করে `expect` বা `ok_or` ব্যবহার করুন।
