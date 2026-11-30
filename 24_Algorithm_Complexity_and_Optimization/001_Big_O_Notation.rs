//! # 001: Big-O Notation (বিগ-ও নোটেশন — $O(1), O(\log n), O(n), O(n \log n), O(n^2)$)
//!
//! ## কেন এটি FAANG ও CP-এর জন্য গুরুত্বপূর্ণ:
//! - Google ইন্টারভিউয়ে কোড লেখার আগেই আপনার সমাধানের Time ও Space Complexity ($O$-notation)
//!   বলে দিতে হয় এবং ইনপুট সীমা ($N = 10^5$ বা $10^6$) দেখে বোঝা যায় কোন কমপ্লেক্সিটি পাস করবে।
//!
//! ## Rough Latency Budget (1 second ~ $10^8$ simple ops):
//! - $N \le 20$: $O(2^n), O(n!)$ | $N \le 5000$: $O(n^2)$ | $N \le 10^6$: $O(n \log n)$ বা $O(n)$

/// $O(1)$ Constant Time
pub fn first_element(slice: &[i32]) -> Option<i32> {
    slice.first().copied()
}

/// $O(\log n)$ Logarithmic Time (Binary Search)
pub fn binary_search_exists(sorted: &[i32], target: i32) -> bool {
    sorted.binary_search(&target).is_ok()
}

/// $O(n)$ Linear Time
pub fn linear_sum(slice: &[i32]) -> i64 {
    slice.iter().map(|&x| x as i64).sum()
}

/// $O(n^2)$ Quadratic Time (যেমন সব pair চেক করা — $N > 10^4$ হলে TLE খায়!)
pub fn count_pairs_equal_sum(nums: &[i32], target: i32) -> usize {
    let mut cnt = 0;
    for i in 0..nums.len() {
        for j in (i + 1)..nums.len() {
            if nums[i] + nums[j] == target {
                cnt += 1;
            }
        }
    }
    cnt
}

fn main() {
    let arr = [1, 2, 3, 4, 5, 6];
    println!("O(1): {:?}, O(log n): {}, O(n): {}, O(n^2) pairs=7: {}",
        first_element(&arr), binary_search_exists(&arr, 4), linear_sum(&arr), count_pairs_equal_sum(&arr, 7));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_complexities() {
        let a = [1, 2, 3, 4];
        assert_eq!(first_element(&a), Some(1));
        assert!(binary_search_exists(&a, 3));
        assert_eq!(linear_sum(&a), 10);
        assert_eq!(count_pairs_equal_sum(&a, 5), 2);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. String concatenation inside loop (`s = s + "a"` নয়, `s.push('a')`) — `String + &str` বা
//    repeated clone অনেক সময় অজান্তে $O(n)$-কে $O(n^2)$ বানিয়ে দেয়!
