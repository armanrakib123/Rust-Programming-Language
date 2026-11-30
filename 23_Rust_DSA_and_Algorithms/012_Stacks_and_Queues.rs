//! # 012: Stacks and Queues (Monotonic Stack ও Sliding Window Maximum)
//!
//! ## কেন এটি FAANG ও CP-এর জন্য গুরুত্বপূর্ণ:
//! - Valid Parentheses, Min Stack, Daily Temperatures, Largest Rectangle in Histogram (Monotonic Stack),
//!   এবং Sliding Window Maximum (Monotonic Deque) — সব FAANG ইন্টারভিউয়ের মূল অস্ত্র!
//!
//! ## Time & Space Complexity:
//! - Monotonic Stack / Deque: Time $O(n)$ (প্রতিটি element সর্বোচ্চ একবার push ও একবার pop হয়), Space $O(n)$

use std::collections::VecDeque;

/// 1. Daily Temperatures (Next Greater Element distance) — Monotonic Decreasing Stack
pub fn daily_temperatures(temps: &[i32]) -> Vec<usize> {
    let mut ans = vec![0; temps.len()];
    let mut stack: Vec<usize> = Vec::new(); // Indices store করছি, value decreasing order-এ

    for (i, &t) in temps.iter().enumerate() {
        while let Some(&top_idx) = stack.last() {
            if temps[top_idx] < t {
                stack.pop();
                ans[top_idx] = i - top_idx;
            } else {
                break;
            }
        }
        stack.push(i);
    }
    ans
}

/// 2. Sliding Window Maximum (`VecDeque` দিয়ে O(n) সময়ে!)
pub fn max_sliding_window(nums: &[i32], k: usize) -> Vec<i32> {
    if k == 0 || nums.is_empty() {
        return vec![];
    }
    let mut dq: VecDeque<usize> = VecDeque::new();
    let mut res = Vec::with_capacity(nums.len().saturating_sub(k) + 1);

    for (i, &val) in nums.iter().enumerate() {
        // Window-এর বাইরে চলে যাওয়া front index বাদ দিই
        if let Some(&front) = dq.front() {
            if front + k <= i {
                dq.pop_front();
            }
        }
        // বর্তমান মানের চেয়ে ছোটগুলো পেছন থেকে ফেলে দিই
        while let Some(&back) = dq.back() {
            if nums[back] <= val {
                dq.pop_back();
            } else {
                break;
            }
        }
        dq.push_back(i);
        if i + 1 >= k {
            res.push(nums[*dq.front().unwrap()]);
        }
    }
    res
}

fn main() {
    println!("Daily temps: {:?}", daily_temperatures(&[73, 74, 75, 71, 69, 72, 76, 73]));
    println!("Max sliding window (k=3): {:?}", max_sliding_window(&[1, 3, -1, -3, 5, 3, 6, 7], 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_monotonic_stack_and_deque() {
        assert_eq!(daily_temperatures(&[73, 74, 75, 71, 69, 72, 76, 73]), vec![1, 1, 4, 2, 1, 1, 0, 0]);
        assert_eq!(max_sliding_window(&[1, 3, -1, -3, 5, 3, 6, 7], 3), vec![3, 3, 5, 5, 6, 7]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Rust-এ Stack-এর জন্য আলাদা টাইপ নেই — `Vec<T>` (`push`/`pop`/`last`) নিজেই সেরা Stack!
//    Queue/Deque-এর জন্য `std::collections::VecDeque<T>` ব্যবহার করুন।
