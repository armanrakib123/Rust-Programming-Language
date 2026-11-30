//! # Assert Macros in Rust
//! 
//! এই মডিউলে Rust-এর বিভিন্ন অ্যাসার্শন ম্যাক্রো (`assert!`, `assert_eq!`, `assert_ne!`) এবং কাস্টম এরর মেসেজ নিয়ে আলোচনা করা হয়েছে।
//!
//! ## Core Concepts:
//! 1. **`assert!(expr)`**: এক্সপ্রেশনটি `true` না হলে প্যানিক করে।
//! 2. **`assert_eq!(left, right)`**: দুটি মান সমান কিনা তা যাচাই করে (`PartialEq` ট্রেইট প্রয়োজন)।
//! 3. **`assert_ne!(left, right)`**: দুটি মান অসমান কিনা তা যাচাই করে।
//! 4. কাস্টম ফরম্যাটেড মেসেজ পাস করা (`format!` ম্যাক্রো স্টাইলে)।

/// একটি সংখ্যা ইভেন (even) কিনা তা যাচাই করে।
pub fn is_even(n: i32) -> bool {
    n % 2 == 0
}

/// দুটি ফ্লোটিং পয়েন্ট নম্বরের কাছাকাছি মান যাচাই করার জন্য ফাংশন (Delta comparison)।
pub fn approximate_equal(a: f64, b: f64, epsilon: f64) -> bool {
    (a - b).abs() < epsilon
}

fn main() {
    println!("=== Assert Macros Demo ===");
    println!("Is 4 even? {}", is_even(4));
    println!("Are 0.1+0.2 and 0.3 close? {}", approximate_equal(0.1 + 0.2, 0.3, 1e-9));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_assert_basic() {
        // সাধারণ assert! ব্যবহার
        let val = is_even(8);
        assert!(val, "Expected 8 to be an even number");
    }

    #[test]
    fn test_assert_eq_and_ne() {
        // assert_eq! এবং assert_ne! এর ব্যবহার
        let x = 10;
        let y = 20;
        assert_eq!(x + 10, y, "Calculation mismatch: {} + 10 != {}", x, y);
        assert_ne!(x, y, "x and y should not be equal");
    }

    #[test]
    fn test_floating_point_precision() {
        // ফ্লোটিং পয়েন্ট তুলনার ক্ষেত্রে এপ্রোক্সিমেশন টেস্ট
        let result = 0.1 + 0.2;
        let expected = 0.3;
        // সরাসরি assert_eq!(0.1 + 0.2, 0.3) ফ্লোট প্রেসিজন এররের কারণে ফেল করতে পারে
        assert!(
            approximate_equal(result, expected, 1e-6),
            "Float comparison failed: got {}, expected {}",
            result,
            expected
        );
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. **Floating Point Comparison**: ফ্লোটিং পয়েন্টে কখনো সরাসরি `assert_eq!` ব্যবহার করবেন না; সর্বদা একটি `epsilon` বা ডেল্টা টলারেন্স ব্যবহার করুন।
// 2. **Custom Messages**: প্রতিটি অ্যাসার্শনে অর্থবহ কাস্টম মেসেজ যুক্ত করুন যাতে ডিবাগিং সহজ হয়।
