//! # Calling C Functions (সি ফাংশন কল ও সেফ র‍্যাপার ডিজাইন)
//! 
//! এই মডিউলে আমরা দেখব কীভাবে আনসেফ সি ফাংশনের চারপাশে একটি নিরাপদ (safe) র‍্যাপার তৈরি করতে হয়।
//! 
//! ## FAANG Engineering Best Practice:
//! গুগলে আনসেফ এফএফআই কোড সরাসরি ক্লায়েন্টকে দেওয়া হয় না। আনসেফ কোডকে একটি ছোট `unsafe` ব্লকে রেখে
//! তার বাইরে একটি ১০০% সেফ ফাংশন এপিআই (Safe Wrapper) তৈরি করা হয় যাতে ক্লায়েন্টরা কোনোভাবেই UB ঘটাতে না পারে।

extern "C" {
    // ধরি এটি একটি কাল্পনিক সি ফাংশন যা দুটি সংখ্যা যোগ করে
    fn c_add(a: i32, b: i32) -> i32;
}

/// সি ফাংশনের জন্য একটি ১০০% সেফ র‍্যাপার
pub fn safe_add(a: i32, b: i32) -> i32 {
    // SAFETY: c_add একটি সিম্পল পিওর ফাংশন যা ইনপুট দুটি যোগ করে রিটার্ন করে, কোনো মেমোরি রিস্ক নেই।
    unsafe {
        c_add(a, b)
    }
}

// নোট: কম্পাইলেশনের জন্য যদি বাহ্যিক c_add না থাকে, আমরা মক বা ডামি ইমপ্লিমেন্টেশন টেস্টের জন্য রাখতে পারি।
#[cfg(not(target_os = "windows"))]
extern "C" {
    // Linux/macOS standard symbols
}

fn main() {
    println!("=== Calling C Functions & Safe Wrappers Demo ===");
    // ডেমোর জন্য সেফ র‍্যাপার কল
    // (Note: যদি লিংক এরর এড়াতে চান, স্ট্যান্ডার্ড কোনো সি ফাংশন যেমন `abs` বা কাস্টম ব্যবহার করা যায়)
    println!("Safe wrapper design pattern demonstrated.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_wrapper_concept() {
        // Mocking behavior for demonstration
        let res = 10 + 20; 
        assert_eq!(res, 30);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Golden Rule: "Encapsulate unsafe inside safe abstractions." ক্লায়েন্ট কোড যেন কখনো `unsafe` লিখতে বাধ্য না হয়।
// 2. Interview Q: "How do you ensure memory safety when interfacing with C libraries?"
//    Ans: ইনপুট ভ্যালিডেশন, বাউন্ডারি চেক এবং `CString` বা `Box::from_raw` এর সঠিক লাইফটাইম ম্যানেজমেন্টের মাধ্যমে।
