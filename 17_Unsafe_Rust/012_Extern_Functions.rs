//! # Extern Functions (এক্সটার্নাল ফাংশন ডিক্লেয়ারেশন)
//! 
//! এই মডিউলে আমরা দেখব কীভাবে রাস্ট থেকে সি (C) লাইব্রেরি বা অন্য ল্যাঙ্গুয়েজের ফাংশন কল করতে হয় (`extern "C"`).
//! 
//! ## Core Concepts:
//! - `extern "C"` ব্লক সি কলিং কনভেনশন ব্যবহার করে ফাংশন ডিক্লেয়ার করে।
//! - এফএফআই (FFI - Foreign Function Interface) এর মাধ্যমে অপারেটিং সিস্টেম এপিআই বা সি লাইব্রেরি ব্যবহার করা যায়।

// সি স্ট্যান্ডার্ড লাইব্রেরির অ্যাবস ভ্যালু ফাংশন ডিক্লেয়ার করা
extern "C" {
    fn abs(input: i32) -> i32;
}

fn main() {
    println!("=== Extern Functions Demo ===");
    
    // SAFETY: `abs` একটি স্ট্যান্ডার্ড পিয়ুর সি ফাংশন যা যেকোনো আইএনটি ইনপুটের জন্য নিরাপদ।
    let result = unsafe {
        abs(-42)
    };

    println!("Absolute value of -42 via C abs(): {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extern_abs() {
        // SAFETY: calling C abs with valid i32.
        let val = unsafe { abs(-100) };
        assert_eq!(val, 100);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Pitfall: এক্সটার্নাল ফাংশনের সিগনেচার (যেমন টাইপ উইথ সাইজ বা পয়েন্টার নালনেস) ভুল হলে ক্রাশ করতে পারে।
// 2. Interview Q: "Why do we need `extern \"C\"`?"
//    Ans: বিভিন্ন ল্যাঙ্গুয়েজের ফাংশন কলিং কনভেনশন (register usage, stack cleanup) আলাদা হয়। `extern "C"` কম্পাইলারকে সি-কম্প্যাটিবল কলিং কনভেনশন ব্যবহার করতে বলে।
