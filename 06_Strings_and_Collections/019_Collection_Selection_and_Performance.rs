//! # 019: Collection Selection & Performance Benchmarks Guide
//!
//! এই ফাইলে Rust Standard Library-র সব প্রধান Collection (`Vec`, `VecDeque`, `BinaryHeap`, `HashMap`, `BTreeMap`, `HashSet`, `BTreeSet`)
//! এর Time/Space Complexity এবং সঠিক নির্বাচনের সিদ্ধান্ত-বৃক্ষ (Decision Matrix) দেওয়া হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - System Design ও Coding Interview-এ সঠিক Data Structure নির্বাচনই `TLE` (Time Limit Exceeded) এবং
//!   Optimal Solution-এর মধ্যে পার্থক্য গড়ে দেয়।
//!
//! ## Collection Complexity Cheat Sheet:
//! | Collection   | Lookup      | Insert (End/Any) | Remove (End/Front) | Memory & Cache      |
//! |--------------|-------------|------------------|--------------------|---------------------|
//! | `Vec<T>`     | O(1) index  | O(1)* / O(n)     | O(1) / O(n)        | Best cache locality |
//! | `VecDeque`   | O(1) index  | O(1)*            | O(1) / O(1)        | Ring buffer         |
//! | `BinaryHeap` | O(1) max    | O(log n)         | O(log n) pop max   | Contiguous array    |
//! | `HashMap`    | O(1) avg    | O(1) avg         | O(1) avg           | Hash table (SwissTable)|
//! | `BTreeMap`   | O(log n)    | O(log n)         | O(log n)           | Cache-friendly BTree|

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::time::Instant;

/// BinaryHeap ব্যবহার করে Top-K Largest Elements নির্ণয় - O(n log k) Time, O(k) Space!
/// (Min-heap তৈরি করতে `std::cmp::Reverse` ব্যবহার করা হয়েছে)
pub fn top_k_largest(nums: &[i32], k: usize) -> Vec<i32> {
    if k == 0 {
        return Vec::new();
    }
    let mut min_heap: BinaryHeap<Reverse<i32>> = BinaryHeap::with_capacity(k + 1);

    for &n in nums {
        min_heap.push(Reverse(n));
        if min_heap.len() > k {
            min_heap.pop(); // সবচেয়ে ছোটটি বের করে দাও
        }
    }

    let mut res: Vec<i32> = min_heap.into_iter().map(|Reverse(x)| x).collect();
    res.sort_unstable_by(|a, b| b.cmp(a)); // Descending order
    res
}

/// Capacity pre-allocation বনাম Dynamic growth-এর সময় তুলনা
pub fn benchmark_preallocation(n: usize) -> (u128, u128) {
    let t1 = Instant::now();
    let mut v1 = Vec::new();
    for i in 0..n {
        v1.push(i);
    }
    let d1 = t1.elapsed().as_nanos();

    let t2 = Instant::now();
    let mut v2 = Vec::with_capacity(n);
    for i in 0..n {
        v2.push(i);
    }
    let d2 = t2.elapsed().as_nanos();

    (d1, d2)
}

fn main() {
    // ১. BinaryHeap (Priority Queue) দিয়ে Top-K নির্ণয়
    let latencies_ms = [12, 450, 23, 890, 5, 120, 999, 34];
    println!("Top 3 highest latencies: {:?}", top_k_largest(&latencies_ms, 3));

    // ২. Pre-allocation micro-benchmark
    let (no_cap_ns, with_cap_ns) = benchmark_preallocation(100_000);
    println!(
        "100k pushes -> Vec::new(): {} ns | Vec::with_capacity(): {} ns",
        no_cap_ns, with_cap_ns
    );

    // ৩. Stack usage summary
    println!("\nStack sizes of collections (64-bit):");
    println!("  Vec<i32>        : {} bytes", std::mem::size_of::<Vec<i32>>());
    println!("  VecDeque<i32>   : {} bytes", std::mem::size_of::<std::collections::VecDeque<i32>>());
    println!("  BinaryHeap<i32> : {} bytes", std::mem::size_of::<BinaryHeap<i32>>());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_top_k_largest() {
        assert_eq!(top_k_largest(&[3, 1, 5, 12, 2, 11], 3), vec![12, 11, 5]);
        assert_eq!(top_k_largest(&[1, 2], 5), vec![2, 1]);
        assert_eq!(top_k_largest(&[1, 2], 0), Vec::<i32>::new());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Rust-এর `HashMap` আসলে Google-এর **SwissTable** (`hashbrown`) implementation ব্যবহার করে,
//    যা SIMD instruction দিয়ে একসাথে ১৬টি bucket metadata চেক করে—অত্যন্ত দ্রুত!
// 2. `BinaryHeap` default-এ **Max-Heap**; Min-Heap বানাতে হলে `std::cmp::Reverse(x)` ব্যবহার করুন।
// 3. যদি আপনার dataset ছোট হয় (< 20 elements), তবে `HashMap`-এর চেয়ে `Vec<(K, V)>`-এ linear scan
//    প্রায়ই দ্রুত হয় CPU cache hit এবং zero hashing overhead-এর কারণে!
