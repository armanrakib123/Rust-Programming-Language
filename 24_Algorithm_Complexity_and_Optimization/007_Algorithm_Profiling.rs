//! # 007: Algorithm Profiling (ইনপুট স্কেলিং ও অ্যালগরিদম বেঞ্চমার্কিং)
//!
//! ## Core Concepts:
//! - একটি অ্যালগরিদম $O(n)$ নাকি $O(n^2)$ তা বাস্তবিক ইনপুট ২x বা ৪x বাড়িয়ে সময় কতগুণ বাড়ে
//!   তা মেপে (Empirical Scaling Test) যাচাই করা যায়!

use std::time::Instant;

pub fn has_duplicate_quadratic(nums: &[i32]) -> bool {
    for i in 0..nums.len() {
        for j in (i + 1)..nums.len() {
            if nums[i] == nums[j] {
                return true;
            }
        }
    }
    false
}

pub fn has_duplicate_linear(nums: &[i32]) -> bool {
    let mut seen = std::collections::HashSet::with_capacity(nums.len());
    nums.iter().any(|&x| !seen.insert(x))
}

fn main() {
    let data: Vec<i32> = (0..4000).collect();

    let t1 = Instant::now();
    let r1 = std::hint::black_box(has_duplicate_quadratic(&data));
    let d1 = t1.elapsed();

    let t2 = Instant::now();
    let r2 = std::hint::black_box(has_duplicate_linear(&data));
    let d2 = t2.elapsed();

    println!("Quadratic: {} ({:?}) | Linear: {} ({:?})", r1, d1, r2, d2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_duplicate_detectors() {
        assert!(has_duplicate_linear(&[1, 2, 3, 1]));
        assert!(!has_duplicate_linear(&[1, 2, 3, 4]));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. ছোট ইনপুটে ($n < 32$) Insertion Sort বা Linear Scan অনেক সময় HashSet বা Merge Sort-এর চেয়ে
//    দ্রুত হয় (low constant factor + cache locality); তাই Hybrid algorithm (`TimSort`, `pdqsort`) সেরা!
