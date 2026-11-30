//! # Panic Testing in Rust
//! 
//! এই মডিউলে কোডের অস্বাভাবিক অবস্থা বা এরর কন্ডিশনে প্যানিক হ্যান্ডলিং এবং `std::panic::catch_unwind` ব্যবহার করে প্যানিক টেস্ট করার পদ্ধতি আলোচনা করা হয়েছে।
//!
//! ## Core Concepts:
//! 1. **`#[should_panic]`**: সাধারণ অ্যাট্রিবিউট যা টেস্টের সময় প্যানিক আশা করে।
//! 2. **`std::panic::catch_unwind`**: রানটাইমে প্যানিক সেফটি বা রিকভারি মেকানিজম টেস্ট করার জন্য প্রোগ্রামমাটিক্যালি প্যানিক ধরা।

use std::panic;

/// ইনপুট জিরো হলে প্যানিক করে, অন্যথায় ইনভার্স রিটার্ন করে।
pub fn safe_inverse(x: f64) -> f64 {
    if x == 0.0 {
        format_and_panic("Division by zero is undefined!");
    }
    1.0 / x
}

fn format_and_panic(msg: &str) -> ! {
    panic!("{}", msg);
}

fn main() {
    println!("=== Panic Testing Demo ===");
    let res = safe_inverse(2.0);
    println!("Inverse of 2.0 = {}", res);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_safe_inverse_zero_panics() {
        // জিরো পাস করলে প্যানিক হওয়া নিশ্চিত করা
        safe_inverse(0.0);
    }

    #[test]
    fn test_catch_unwind_programmatically() {
        // catch_unwind ব্যবহার করে কোডের ভেতরের প্যানিক প্রোগ্রামমাটিক্যালি ক্যাপচার করা
        let result = panic::catch_unwind(|| {
            safe_inverse(0.0);
        });

        assert!(result.is_err(), "Expected code to panic, but it did not");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. **Panic vs Result**: প্রোডাকশন সিস্টেমে রিকভার করার মতো এররের জন্য `Result<T, E>` ব্যবহার করা উচিত, প্যানিক (`panic!`) কেবল আনরিকভারিবেল ক্র্যাশ বা ইনভ্যারিয়েন্ট ভায়োলেশনের জন্য।
// 2. **Catch Unwind**: থ্রেড বা সেফটি বাউন্ডারিতে প্যানিক বাউন্ডারি ক্রস করা রোধ করতে `catch_unwind` অত্যন্ত কার্যকর।
