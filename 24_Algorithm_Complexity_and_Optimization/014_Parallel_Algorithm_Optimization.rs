//! # 014: Parallel Algorithm Optimization (প্যারালাল ডিভাইড-এন্ড-কনকার ও Amdahl's Law)
//!
//! ## Core Concepts:
//! - **Amdahl's Law**: প্রোগ্রামের $P$ অংশ parallel করা গেলেও $(1-P)$ sequential থাকলে সর্বোচ্চ
//!   Speedup = $\frac{1}{(1-P) + P/N}$ (অর্থাৎ 10% sequential হলে 1000 core দিলেও 10x-এর বেশি speedup পাবেন না!)।
//! - **Granularity Threshold**: কাজ খুব ছোট হলে thread spawn/sync খরচ কাজের চেয়ে বেশি হয় ->
//!   `if slice.len() < THRESHOLD` হলে sequential fallback দিন!

use std::thread;

pub fn parallel_merge_sort(arr: &mut [i32]) {
    const SEQ_THRESHOLD: usize = 2048;
    if arr.len() <= SEQ_THRESHOLD {
        arr.sort_unstable();
        return;
    }

    let mid = arr.len() / 2;
    let (left, right) = arr.split_at_mut(mid);

    thread::scope(|s| {
        s.spawn(|| parallel_merge_sort(left));
        parallel_merge_sort(right);
    });

    // Two sorted halves merge করি
    let mut merged = Vec::with_capacity(arr.len());
    let (mut i, mut j) = (0, 0);
    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            merged.push(left[i]);
            i += 1;
        } else {
            merged.push(right[j]);
            j += 1;
        }
    }
    merged.extend_from_slice(&left[i..]);
    merged.extend_from_slice(&right[j..]);
    arr.copy_from_slice(&merged);
}

fn main() {
    let mut data: Vec<i32> = (0..5000).rev().collect();
    parallel_merge_sort(&mut data);
    println!("First 5 sorted: {:?}", &data[..5]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parallel_sort() {
        let mut v: Vec<i32> = (0..3000).rev().collect();
        parallel_merge_sort(&mut v);
        assert!(v.windows(2).all(|w| w[0] <= w[1]));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Notice: ডান পাশের half-এর জন্য নতুন thread spawn না করে বর্তমান thread-এ চালালে thread
//    spawn সংখ্যা অর্ধেক হয় (Work-stealing deque pattern)!
