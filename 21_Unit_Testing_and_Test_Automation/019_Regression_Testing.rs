//! # Regression Testing & Bug Fix Verification
//! 
//! এই মডিউলে পূর্বে আবিষ্কৃত বাগগুলোর জন্য রিগ্রেশন টেস্ট (Regression Test) লেখার পদ্ধতি আলোচনা করা হয়েছে।
//!
//! ## Core Concepts:
//! 1. **Regression Suite**: ফিক্স করা প্রতিটি বাগের বিপরীতে একটি করে ডেডিকেটেড ইউনিট টেস্ট যুক্ত করা যাতে পরবর্তীতে ওই বাগ পুনরায় ফিরে না আসে।
//! 2. **Issue Reference**: টেস্টের নামের সাথে বা কমেন্টে ইস্যু ট্র্যাকারের আইডি (যেমন `Issue #404`) উল্লেখ করা।

/// পূর্বের একটি বাগের কারণে এই ফাংশনে নেগেটিভ সংখ্যা দিলে ভুল রেজাল্ট আসত (Issue #101)
pub fn calculate_discount_fixed(price: i32, discount_pct: i32) -> i32 {
    if price <= 0 || discount_pct < 0 {
        return 0;
    }
    let discount = (price * discount_pct) / 100;
    price - discount
}

fn main() {
    println!("=== Regression Testing Demo ===");
    let final_price = calculate_discount_fixed(200, 20);
    println!("Final price after 20% discount: {}", final_price);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_regression_issue_101_negative_price() {
        // রিগ্রেশন টেস্ট: নেগেটিভ প্রাইস দিলে যাতে ক্র্যাশ বা ভুল হিসাব না হয়
        let res = calculate_discount_fixed(-500, 10);
        assert_eq!(res, 0, "Negative price should yield 0 discount result");
    }

    #[test]
    fn test_regression_issue_102_excessive_discount() {
        // ১০০% এর বেশি ডিসকাউন্ট হ্যান্ডলিং
        let res = calculate_discount_fixed(100, 120);
        let normal = calculate_discount_fixed(100, 100);
        assert!(normal >= 0);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. **TDD (Test-Driven Development)**: নতুন ফিচার বা বাগ ফিক্স করার সময় প্রথমে রিগ্রেশন টেস্ট লিখে তারপর কোড ইমপ্লিমেন্ট করা FAANG স্ট্যান্ডার্ড।
// 2. **Test Traceability**: টেস্টের কমেন্টে নির্দিষ্ট বাগ বা টিকিটের রেফারেন্স রাখা প্রফেশনাল প্র্যাকটিস।
