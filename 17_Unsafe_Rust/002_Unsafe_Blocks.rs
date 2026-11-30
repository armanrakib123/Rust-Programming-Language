//! # Unsafe Blocks (আনসেফ ব্লক স্কোপিং)
//! 
//! এই মডিউলে আমরা শিখব কিভাবে কোডে `unsafe` ব্লক ছোট এবং সুনির্দিষ্ট (scoped) রাখতে হয়।
//! 
//! ## FAANG / Google Engineering Best Practice:
//! Google-এর কোড রিভিউ গাইডলাইন অনুযায়ী, `unsafe` ব্লকের স্কোপ সবসময় সর্বনিম্ন রাখতে হবে।
//! পুরো ফাংশন বা পুরো মডিউল `unsafe` করার চেয়ে শুধু সেই নির্দিষ্ট স্টেটমেন্ট বা এক্সপ্রেশনটি
//! `unsafe` ব্লকে রাখা উচিত যেখানে র পয়েন্টার এক্সেস হচ্ছে। এতে কোডের সেফটি অডিট করা সহজ হয়।

/// একটি ফাংশন যেখানে আমরা সূক্ষ্মভাবে `unsafe` ব্লক স্কোপ করেছি।
fn calculate_safe_and_unsafe(a: i32, b: i32) -> i32 {
    let sum = a + b; // সেফ কোড

    let boxed = Box::new(42);
    let raw_ptr: *const i32 = &*boxed;

    // SAFETY: raw_ptr একটি ভ্যালিড এবং লাইভ বক্স হিপ মেমোরিকে পয়েন্ট করছে।
    let deref_val = unsafe { *raw_ptr };

    sum + deref_val
}

fn main() {
    println!("=== Unsafe Blocks Scoping Demo ===");
    let result = calculate_safe_and_unsafe(10, 20);
    println!("Result: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate() {
        assert_eq!(calculate_safe_and_unsafe(5, 5), 52);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Pitfall: `unsafe fn` বনাম `unsafe {}` ব্লক গুলিয়ে ফেলা। `unsafe fn` পুরো ফাংশন বডিকে
//    আনসেফ ডিক্লেয়ার করে, যা এড়ানো উচিত যদি না একান্তই প্রয়োজন হয়।
// 2. Best Practice: এনক্যাপসুলেশন - আনসেফ কোডকে সেফ এপিআই-এর ভেতরে লুকিয়ে ফেলা যাতে ক্লায়েন্ট
//    কড সবসময় সেফ থাকে (Zero-cost safe abstractions).
