//! # 015: Heaps and Priority Queues (`std::collections::BinaryHeap`)
//!
//! ## কেন এটি FAANG ও CP-এর জন্য গুরুত্বপূর্ণ:
//! - Top-K Elements, Merge K Sorted Lists, Dijkstra's Algorithm, এবং Running Median —
//!   সবগুলোতে Priority Queue (`BinaryHeap`) ব্যবহৃত হয়।
//!
//! ## Core Concepts:
//! - Rust-এর `BinaryHeap<T>` হলো **Max-Heap**।
//! - **Min-Heap** বানানোর দুটি Rust-idiomatic উপায়: `std::cmp::Reverse(val)` অথবা custom `Ord`।
//!
//! ## Time & Space Complexity:
//! - Kth Largest using Min-Heap of size $k$: Time $O(n \log k)$, Space $O(k)$

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// 1. Kth Largest Element using Min-Heap (`Reverse`) of size K
pub fn kth_largest(nums: &[i32], k: usize) -> Option<i32> {
    if k == 0 || nums.len() < k {
        return None;
    }
    let mut min_heap: BinaryHeap<Reverse<i32>> = BinaryHeap::with_capacity(k + 1);
    for &n in nums {
        min_heap.push(Reverse(n));
        if min_heap.len() > k {
            min_heap.pop(); // সবচেয়ে ছোটটি ফেলে দিই, কেবল বড় k-টি থাকবে
        }
    }
    min_heap.peek().map(|r| r.0)
}

/// 2. Two-Heap Running Median Finder (Max-Heap for lower half, Min-Heap for upper half)
pub struct MedianFinder {
    lowers: BinaryHeap<i32>,           // Max-heap
    uppers: BinaryHeap<Reverse<i32>>,  // Min-heap
}

impl MedianFinder {
    pub fn new() -> Self {
        Self {
            lowers: BinaryHeap::new(),
            uppers: BinaryHeap::new(),
        }
    }

    pub fn add_num(&mut self, num: i32) {
        self.lowers.push(num);
        if let Some(max_low) = self.lowers.pop() {
            self.uppers.push(Reverse(max_low));
        }
        if self.uppers.len() > self.lowers.len() {
            if let Some(Reverse(min_up)) = self.uppers.pop() {
                self.lowers.push(min_up);
            }
        }
    }

    pub fn median(&self) -> f64 {
        if self.lowers.len() > self.uppers.len() {
            *self.lowers.peek().unwrap() as f64
        } else {
            (*self.lowers.peek().unwrap() as f64 + self.uppers.peek().unwrap().0 as f64) / 2.0
        }
    }
}

fn main() {
    println!("3rd largest in [3,2,1,5,6,4]: {:?}", kth_largest(&[3, 2, 1, 5, 6, 4], 3));

    let mut mf = MedianFinder::new();
    for x in [5, 15, 1, 3] {
        mf.add_num(x);
    }
    println!("Median of [5, 15, 1, 3]: {}", mf.median());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_heaps() {
        assert_eq!(kth_largest(&[3, 2, 3, 1, 2, 4, 5, 5, 6], 4), Some(4));
        let mut mf = MedianFinder::new();
        mf.add_num(1);
        mf.add_num(2);
        assert!((mf.median() - 1.5).abs() < 1e-9);
        mf.add_num(3);
        assert!((mf.median() - 2.0).abs() < 1e-9);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Float (`f64`) সরাসরি `BinaryHeap`-এ রাখা যায় না কারণ `NaN`-এর কারণে `f64` `Ord` নয় (`PartialOrd` মাত্র)!
//    তাই distance/weight হিসেবে integer বা ordered wrapper ব্যবহার করুন।
