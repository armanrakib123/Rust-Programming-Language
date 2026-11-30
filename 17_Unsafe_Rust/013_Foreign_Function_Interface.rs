//! # Foreign Function Interface (FFI বেসিক্স)
//! 
//! এই মডিউলে আমরা সি এবং রাস্টের ডাটা টাইপ ম্যাপিং নিয়ে আলোচনা করব।
//! 
//! ## Core Concepts:
//! - সি এবং রাস্টের প্রিমিটিভ টাইপের সাইজ অনেক সময় আলাদা হতে পারে (যেমন `int` বনাম `i32`).
//! - তাই রাস্টে `std::os::raw` বা `core::ffi` মডিউলের টাইপ ব্যবহার করা উচিত (যেমন `c_int`, `c_char`, `c_void`).

use std::os::raw::c_int;

extern "C" {
    fn puts(s: *const std::os::raw::c_char) -> c_int;
}

fn main() {
    println!("=== Foreign Function Interface Demo ===");
    
    let message = std::ffi::CString::new("Hello from Rust via C puts!").unwrap();

    // SAFETY: message একটি ভ্যালিড নাল-টার্মিনেটেড সি-স্ট্রিং পয়েন্টার পাস করছে।
    unsafe {
        puts(message.as_ptr());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ffi_string_conversion() {
        let c_str = std::ffi::CString::new("test").unwrap();
        assert!(!c_str.as_ptr().is_null());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Pitfall: রাস্টের `String` নাল-টার্মিনেটেড (`\0` শেষে থাকে না) হয় না, তাই সি-তে পাঠাতে হলে `CString` ব্যবহার করতে হবে।
// 2. Interview Q: "What is `CString` vs `&str` in FFI?"
//    Ans: `CString` মেমোরিতে শেষে নাল বাই이트 (`\0`) সহ অ্যালোকেট হয় যা সি ফাংশন এক্সপেক্ট করে।
