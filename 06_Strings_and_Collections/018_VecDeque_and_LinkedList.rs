//! # 018: `VecDeque<T>` এবং `LinkedList<T>` (Queues, Ring Buffers & Why LinkedList Is Rare)
//!
//! এই ফাইলে Double-ended Queue (`VecDeque`) ও Doubly-Linked List (`LinkedList`)-এর পার্থক্য,
//! BFS / Sliding Window Maximum-এ `VecDeque`-এর ব্যবহার এবং cache locality ব্যাখ্যা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - `Vec::remove(0)` হলো `O(n)`, কিন্তু `VecDeque::pop_front()` হলো **`O(1)`**!
//! - BFS (Breadth-First Search), Rate Limiter (Sliding Window Log), এবং Monotonic Queue-তে `VecDeque` অপরিহার্য।
//! - Rust-এ প্রায় ৯৯% ক্ষেত্রে `LinkedList`-এর বদলে `Vec` বা `VecDeque` অনেক দ্রুত।
//!
//! ## Core Concepts:
//! - `VecDeque<T>`: Growable **Ring Buffer** (Circular array) — দুই প্রান্ত থেকেই `O(1)` amortized push/pop।
//! - `LinkedList<T>`: প্রতিটি node-এ আলাদা heap allocation ও pointer chasing (Cache miss বেশি)।

use std::collections::{LinkedList, VecDeque};

/// Sliding Window Maximum using Monotonic Deque - O(n) Time, O(k) Space (FAANG Classic!)
pub fn max_sliding_window(nums: &[i32], k: usize) -> Vec<i32> {
    if k == 0 || nums.is_empty() {
        return Vec::new();
    }
    let mut result = Vec::with_capacity(nums.len().saturating_sub(k) + 1);
    // Deque-তে indices রাখব, যাতে values decreasing order-এ থাকে
    let mut dq: VecDeque<usize> = VecDeque::with_capacity(k);

    for i in 0..nums.len() {
        // Window-র বাইরে চলে যাওয়া পুরনো index সামনে থেকে সরাও
        if let Some(&front_idx) = dq.front() {
            if front_idx + k <= i {
                dq.pop_front();
            }
        }
        // বর্তমান element-এর চেয়ে ছোট element গুলো পেছন থেকে সরাও
        while let Some(&back_idx) = dq.back() {
            if nums[back_idx] <= nums[i] {
                dq.pop_back();
            } else {
                break;
            }
        }
        dq.push_back(i);

        // প্রথম পূর্ণ window তৈরি হলে ফলাফল যোগ করো
        if i + 1 >= k {
            result.push(nums[*dq.front().unwrap()]);
        }
    }
    result
}

fn main() {
    // ১. VecDeque হিসেবে Queue (FIFO)
    let mut bfs_queue = VecDeque::new();
    bfs_queue.push_back("Node-1");
    bfs_queue.push_back("Node-2");
    bfs_queue.push_front("Priority-0"); // সামনেও O(1)-এ যোগ করা যায়

    while let Some(node) = bfs_queue.pop_front() {
        println!("Processing: {}", node);
    }

    // ২. Sliding Window Maximum (O(n))
    let nums = [1, 3, -1, -3, 5, 3, 6, 7];
    println!("Sliding window max (k=3): {:?}", max_sliding_window(&nums, 3));

    // ৩. LinkedList (খুবই বিরল ব্যবহার: শুধু O(1) list splitting/splicing দরকার হলে)
    let mut list1: LinkedList<i32> = [1, 2, 3].into_iter().collect();
    let mut list2: LinkedList<i32> = [4, 5].into_iter().collect();
    list1.append(&mut list2); // O(1) pointer splice! list2 এখন খালি।
    println!("Spliced LinkedList: {:?}", list1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_max_sliding_window() {
        assert_eq!(
            max_sliding_window(&[1, 3, -1, -3, 5, 3, 6, 7], 3),
            vec![3, 3, 5, 5, 6, 7]
        );
        assert_eq!(max_sliding_window(&[1], 1), vec![1]);
        assert_eq!(max_sliding_window(&[], 3), Vec::<i32>::new());
    }

    #[test]
    fn test_vecdeque_fifo() {
        let mut q = VecDeque::from([10, 20]);
        q.push_back(30);
        assert_eq!(q.pop_front(), Some(10));
        assert_eq!(q.pop_back(), Some(30));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Interview Question: Rust-এ Doubly Linked List লেখা কঠিন কেন এবং `std::collections::LinkedList` কেন এড়ানো হয়?
//    উত্তর: (ক) প্রতিটি node-এ দুটি pointer (`prev`, `next`) থাকায় Ownership/Borrow Checker-এর সাথে সংঘর্ষ হয় (অভ্যন্তরে `NonNull`/`unsafe` লাগে)।
//    (খ) Modern CPU-তে Cache miss-এর কারণে `VecDeque` প্রায় সব workload-এ `LinkedList`-কে হারিয়ে দেয়।
// 2. `VecDeque`-এর internal memory সবসময় contiguous নাও হতে পারে (wrap-around এর কারণে), তবে
//    `dq.make_contiguous()` কল করলে `O(n)`-এ `&mut [T]` slice পাওয়া যায়!
