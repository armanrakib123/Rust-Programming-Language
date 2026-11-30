//! # Topic: `while` Loops (`while` লুপ)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Two-pointer algorithm, Binary Search, Sliding Window, এবং BFS queue processing-এর
//!   মতো অ্যালগরিদমে যখন iteration সংখ্যা আগে থেকে জানা থাকে না, তখন `while` সবচেয়ে কার্যকর।
//! - `while` সবসময় `()` (unit type) রিটার্ন করে — `break value;` `while` লুপে সাপোর্ট করে না
//!   (কারণ condition প্রথমবারেই false হলে loop নাও চলতে পারে)।
//!
//! ## Core Concepts:
//! - Condition-based iteration: `while condition { ... }`
//! - `while let` হলো pattern matching যুক্ত while লুপের বিশেষ রূপ।
//! - Time Complexity উদাহরণ: Binary Search O(log N)

/// Sorted slice-এ Binary Search (`while` লুপের আদর্শ FAANG ব্যবহার)।
pub fn binary_search(nums: &[i32], target: i32) -> Option<usize> {
    if nums.is_empty() {
        return None;
    }

    let mut left: usize = 0;
    let mut right: usize = nums.len() - 1;

    // শর্ত: left <= right থাকা পর্যন্ত সার্চ চলবে
    while left <= right {
        // Overflow এড়াতে `(left + right) / 2`-এর বদলে `left + (right - left) / 2`
        let mid = left + (right - left) / 2;

        if nums[mid] == target {
            return Some(mid);
        } else if nums[mid] < target {
            left = mid + 1;
        } else {
            // `usize` 0 থেকে 1 বিয়োগ করলে underflow panic হয়! তাই checked_sub বা guard দরকার
            if mid == 0 {
                break;
            }
            right = mid - 1;
        }
    }

    None
}

/// সংখ্যার অঙ্কগুলোর (digits) যোগফল বের করে `while` দিয়ে।
pub fn sum_of_digits(mut n: u32) -> u32 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

fn main() {
    let sorted = [2, 5, 8, 12, 16, 23, 38, 56];
    println!("Find 23: {:?}", binary_search(&sorted, 23));
    println!("Find 1: {:?}", binary_search(&sorted, 1));

    println!("Sum of digits (9472): {}", sum_of_digits(9472));

    // `while let` দিয়ে stack থেকে পপ করা
    let mut stack = vec![10, 20, 30];
    while let Some(top) = stack.pop() {
        println!("Popped from stack: {}", top);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_binary_search_edge_cases() {
        assert_eq!(binary_search(&[], 5), None);
        assert_eq!(binary_search(&[10], 10), Some(0));
        assert_eq!(binary_search(&[10], 5), None); // mid == 0 underflow check
        assert_eq!(binary_search(&[1, 3, 5, 7, 9], 7), Some(3));
    }

    #[test]
    fn test_sum_of_digits() {
        assert_eq!(sum_of_digits(0), 0);
        assert_eq!(sum_of_digits(12345), 15);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `usize` Underflow in Binary Search: `right = mid - 1` করার সময় `mid == 0` হলে
//    `usize` underflow হয়ে panic করবে। হয় `mid == 0` চেক করুন, অথবা half-open range
//    `[left, right)` (`while left < right`) ব্যবহার করুন।
// 2. Termination Proof: প্রতিটি `while` লুপ লেখার পর নিশ্চিত হন যে loop variant প্রতি
//    iteration-এ এগোচ্ছে, যাতে infinite loop না হয়।
// 3. `while` cannot `break value`: `while` থেকে value রিটার্ন করা যায় না; দরকার হলে `loop` ব্যবহার করুন।
