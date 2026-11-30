//! # 005: Sliding Window (স্লাইডিং উইন্ডো প্যাটার্ন)
//!
//! ## কেন এটি FAANG ও CP-এর জন্য গুরুত্বপূর্ণ:
//! - Substring / Subarray সংক্রান্ত যেকোনো contiguous range সমস্যা (Longest Substring Without
//!   Repeating Characters, Minimum Window Substring) $O(n)$ সময়ে সমাধানের সেরা টেকনিক।
//!
//! ## Time & Space Complexity:
//! - Time: $O(n)$ (প্রতিটি উপাদান সর্বাধিক ২ বার visited হয়: একবার `right`, একবার `left` দ্বারা)
//! - Space: $O(1)$ ASCII array বা $O(k)$ distinct chars

/// 1. Longest Substring Without Repeating Characters (Variable-size Sliding Window)।
pub fn length_of_longest_unique_substring(s: &str) -> usize {
    let bytes = s.as_bytes();
    let mut last_seen = [None::<usize>; 256];
    let mut left = 0usize;
    let mut best = 0usize;

    for (right, &b) in bytes.iter().enumerate() {
        if let Some(prev_idx) = last_seen[b as usize] {
            // `left`-কে কেবল সামনে আগাবো, পেছনে যেন না যায়
            left = left.max(prev_idx + 1);
        }
        last_seen[b as usize] = Some(right);
        best = best.max(right - left + 1);
    }
    best
}

/// 2. Minimum Size Subarray Sum >= Target (Positive integers only)।
pub fn min_subarray_len(target: i32, nums: &[i32]) -> usize {
    let mut left = 0usize;
    let mut sum = 0i32;
    let mut min_len = usize::MAX;

    for (right, &val) in nums.iter().enumerate() {
        sum += val;
        while sum >= target {
            min_len = min_len.min(right - left + 1);
            sum -= nums[left];
            left += 1;
        }
    }
    if min_len == usize::MAX { 0 } else { min_len }
}

fn main() {
    println!("Longest unique in 'abcabcbb': {}", length_of_longest_unique_substring("abcabcbb"));
    println!("Min subarray sum>=7 in [2,3,1,2,4,3]: {}", min_subarray_len(7, &[2, 3, 1, 2, 4, 3]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sliding_window() {
        assert_eq!(length_of_longest_unique_substring("pwwkew"), 3);
        assert_eq!(length_of_longest_unique_substring("abba"), 2);
        assert_eq!(min_subarray_len(7, &[2, 3, 1, 2, 4, 3]), 2);
        assert_eq!(min_subarray_len(100, &[1, 2, 3]), 0);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `"abba"` টেস্ট কেসে `left = left.max(prev_idx + 1)` না লিখলে `'a'`-তে পৌঁছে `left` পেছনে চলে যাবে!
// 2. Negative numbers থাকলে Sliding Window কাজ করে না (monotonicity ভাঙে); তখন Prefix Sum + HashMap লাগে।
