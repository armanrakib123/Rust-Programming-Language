//! # 001: Arrays and Vectors in DSA (অ্যারে ও ভেক্টর — FAANG & CP ভিত্তি)
//!
//! ## কেন এটি FAANG ও CP-এর জন্য গুরুত্বপূর্ণ:
//! - Google/Meta ইন্টারভিউয়ের প্রায় 35% প্রশ্নই Array/Vec ম্যানিপুলেশন (Kadane's, Dutch National Flag,
//!   Product Except Self, Rotate Array, Merge Intervals) থেকে আসে।
//!
//! ## Time & Space Complexity:
//! - Kadane's Maximum Subarray: Time $O(n)$, Space $O(1)$
//! - Product of Array Except Self: Time $O(n)$, Space $O(1)$ extra (output বাদে)

/// Kadane's Algorithm: সর্বোচ্চ যোগফলের contiguous subarray খুঁজে বের করে।
pub fn max_subarray_sum(nums: &[i32]) -> i32 {
    assert!(!nums.is_empty(), "Array must not be empty");
    let mut current_max = nums[0];
    let mut global_max = nums[0];

    for &x in &nums[1..] {
        // হয় আগের subarray-এর সাথে যোগ করবো, নাহলে `x` থেকে নতুন subarray শুরু করবো
        current_max = x.max(current_max + x);
        global_max = global_max.max(current_max);
    }
    global_max
}

/// Product of Array Except Self (division ছাড়াই!) — Prefix & Suffix Pass
pub fn product_except_self(nums: &[i32]) -> Vec<i32> {
    let n = nums.len();
    let mut ans = vec![1; n];

    // ১. বাম দিক থেকে prefix product বসাই
    let mut prefix = 1;
    for i in 0..n {
        ans[i] = prefix;
        prefix *= nums[i];
    }

    // ২. ডান দিক থেকে suffix product গুণ করি
    let mut suffix = 1;
    for i in (0..n).rev() {
        ans[i] *= suffix;
        suffix *= nums[i];
    }
    ans
}

fn main() {
    let arr = [-2, 1, -3, 4, -1, 2, 1, -5, 4];
    println!("Max Subarray Sum (Kadane): {}", max_subarray_sum(&arr));
    println!("Product Except Self [1,2,3,4]: {:?}", product_except_self(&[1, 2, 3, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kadane() {
        assert_eq!(max_subarray_sum(&[-2, 1, -3, 4, -1, 2, 1, -5, 4]), 6);
        assert_eq!(max_subarray_sum(&[-5, -2, -9]), -2); // সব negative হলে সর্বোচ্চটি আসবে
    }

    #[test]
    fn test_product_except_self() {
        assert_eq!(product_except_self(&[1, 2, 3, 4]), vec![24, 12, 8, 6]);
        assert_eq!(product_except_self(&[-1, 1, 0, -3, 3]), vec![0, 0, 9, 0, 0]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Negative-only array-তে Kadane-র শুরু `0` দিয়ে করবেন না, `nums[0]` দিয়ে করুন!
// 2. Rust-এ `(0..n).rev()` reverse index লুপ লেখার সবচেয়ে নিরাপদ উপায় (`usize` underflow হয় না)।
