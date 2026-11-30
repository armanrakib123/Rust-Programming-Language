//! # 010: `Vec<T>` Basics (Dynamic Array)
//!
//! এই ফাইলে Rust-এর সবচেয়ে বেশি ব্যবহৃত collection `Vec<T>`-এর Memory Layout, তৈরি করার উপায় ও Safe Indexing আলোচনা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - `Vec<T>` contiguous heap memory ব্যবহার করে, তাই CPU Cache Locality অসাধারণ (LinkedList-এর চেয়ে বহুগুণ দ্রুত)।
//! - প্রায় প্রতিটি algorithmic interview (Sliding Window, Two Pointers, DP, Stack) `Vec<T>`-এর ওপর ভিত্তি করে।
//!
//! ## Core Concepts:
//! - Stack Layout: `ptr`, `len`, `capacity` = `3 * usize` (24 bytes on 64-bit)।
//! - `vec![1, 2, 3]`: Macro দিয়ে সহজে তৈরি; `vec![0; 100]` দিয়ে ১০০টি শূন্য তৈরি।
//! - `v[i]` out-of-bounds হলে panic করে; `v.get(i)` নিরাপদ `Option<&T>` দেয়।

/// Safe binary search wrapper যা sorted slice-এ O(log n)-এ কাজ করে
pub fn find_target_index(nums: &[i32], target: i32) -> Option<usize> {
    nums.binary_search(&target).ok()
}

/// Sliding Window Maximum Sum (size k) - O(n) Time, O(1) Extra Space
pub fn max_window_sum(nums: &[i32], k: usize) -> Option<i32> {
    if k == 0 || k > nums.len() {
        return None;
    }
    let mut window_sum: i32 = nums[..k].iter().sum();
    let mut max_sum = window_sum;

    for i in k..nums.len() {
        window_sum += nums[i] - nums[i - k];
        if window_sum > max_sum {
            max_sum = window_sum;
        }
    }
    Some(max_sum)
}

fn main() {
    // ১. খালি Vec ও `with_capacity`
    let mut v1: Vec<i32> = Vec::new();
    v1.push(10);
    v1.push(20);

    // ২. `vec!` macro ও pre-sized allocation
    let mut v2 = vec![1, 2, 3, 4, 5];
    let dp_table = vec![-1_i32; 10]; // 10টি -1 দিয়ে initialized
    println!("v2: {:?}, dp_table len: {}", v2, dp_table.len());

    // ৩. Safe access (`get`) বনাম Direct indexing (`[]`)
    match v2.get(10) {
        Some(val) => println!("Found: {}", val),
        None => println!("Index 10 out of bounds (safe)!"),
    }

    // ৪. Mutable access via `get_mut`
    if let Some(elem) = v2.get_mut(2) {
        *elem *= 10;
    }
    println!("Modified v2: {:?}", v2);

    // ৫. Capacity tracking (Growth observation)
    let mut growth = Vec::with_capacity(4);
    for i in 0..6 {
        growth.push(i);
        println!("Push {} -> len: {}, cap: {}", i, growth.len(), growth.capacity());
    }

    // ৬. Sliding Window উদাহরণ
    let arr = vec![2, 1, 5, 1, 3, 2];
    println!("Max sum (k=3): {:?}", max_window_sum(&arr, 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_max_window_sum() {
        assert_eq!(max_window_sum(&[2, 1, 5, 1, 3, 2], 3), Some(9));
        assert_eq!(max_window_sum(&[1, 2], 5), None);
        assert_eq!(max_window_sum(&[1, 2], 0), None);
    }

    #[test]
    fn test_binary_search() {
        let sorted = vec![10, 20, 30, 40, 50];
        assert_eq!(find_target_index(&sorted, 30), Some(2));
        assert_eq!(find_target_index(&sorted, 25), None);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Function parameter হিসেবে `&Vec<T>`-এর বদলে `&[T]` (Slice) নিন! কারণ `&Vec<T>` এবং array `&[T; N]`
//    উভয়ই `&[T]`-তে Deref coercion হয়।
// 2. Zero-sized types (যেমন `Vec<()>`) কোনো heap memory allocate করে না (`capacity == usize::MAX`)!
// 3. Out-of-bounds panic এড়াতে user/dynamic index-এ সবসময় `.get(idx)` ব্যবহার করুন।
