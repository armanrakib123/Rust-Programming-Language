//! # 004: Two Pointers (টু-পয়েন্টার টেকনিক)
//!
//! ## কেন এটি FAANG ও CP-এর জন্য গুরুত্বপূর্ণ:
//! - Sorted array, palindrome, Trapping Rain Water, এবং 3Sum-এর মতো সমস্যায় nested loop
//!   $O(n^2)$ থেকে $O(n)$ এবং Space $O(1)$-এ নামিয়ে আনতে Two Pointers জাদুর মতো কাজ করে।
//!
//! ## Time & Space Complexity:
//! - Container With Most Water: Time $O(n)$, Space $O(1)$
//! - 3Sum: Time $O(n^2)$, Space $O(1)$ extra

/// 1. Container With Most Water — দুটি pointer দুই প্রান্ত থেকে ভেতরে আসে।
pub fn max_area(heights: &[i32]) -> i32 {
    if heights.len() < 2 {
        return 0;
    }
    let (mut left, mut right) = (0, heights.len() - 1);
    let mut best = 0;

    while left < right {
        let width = (right - left) as i32;
        let h = heights[left].min(heights[right]);
        best = best.max(width * h);
        // যেদিকের দেয়াল ছোট সেদিকে এগোলে বড় দেয়াল পাওয়ার সম্ভাবনা থাকে
        if heights[left] < heights[right] {
            left += 1;
        } else {
            right -= 1;
        }
    }
    best
}

/// 2. 3Sum (Unique Triplets summing to 0) — Sort + Two Pointers with duplicate skipping।
pub fn three_sum(mut nums: Vec<i32>) -> Vec<[i32; 3]> {
    nums.sort_unstable();
    let mut res = Vec::new();
    let n = nums.len();

    for i in 0..n {
        if nums[i] > 0 {
            break; // Sorted থাকায় আর 0 বানানো সম্ভব নয়
        }
        if i > 0 && nums[i] == nums[i - 1] {
            continue; // Duplicate skip
        }
        let (mut l, mut r) = (i + 1, n.saturating_sub(1));
        while l < r {
            let sum = nums[i] + nums[l] + nums[r];
            if sum < 0 {
                l += 1;
            } else if sum > 0 {
                r -= 1;
            } else {
                res.push([nums[i], nums[l], nums[r]]);
                l += 1;
                r -= 1;
                while l < r && nums[l] == nums[l - 1] {
                    l += 1;
                }
                while l < r && nums[r] == nums[r + 1] {
                    r -= 1;
                }
            }
        }
    }
    res
}

fn main() {
    println!("Max Water Area: {}", max_area(&[1, 8, 6, 2, 5, 4, 8, 3, 7]));
    println!("3Sum [-1,0,1,2,-1,-4]: {:?}", three_sum(vec![-1, 0, 1, 2, -1, -4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_two_pointers() {
        assert_eq!(max_area(&[1, 8, 6, 2, 5, 4, 8, 3, 7]), 49);
        assert_eq!(three_sum(vec![-1, 0, 1, 2, -1, -4]), vec![[-1, -1, 2], [-1, 0, 1]]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Rust-এ `right` pointer `usize` হওয়ায় `right -= 1` করার আগে অবশ্যই নিশ্চিত হন `left < right`
//    (যাতে `right` 0 থেকে কমে underflow না করে!)।
