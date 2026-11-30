//! # 009: Linux `perf` Tool Introduction (সিএসপিইউ ও হার্ডওয়্যার কাউন্টার প্রোফাইলিং)
//!
//! ## CLI Commands (Linux Production Profiling):
//! ```bash
//! perf stat ./target/release/my_app               # CPU cycles, instructions/cycle (IPC), cache-misses, branch-misses
//! perf record -F 99 -g ./target/release/my_app    # 99Hz sampling + call graph
//! perf report                                     # Interactive terminal UI-তে hotspot দেখা
//! ```
//!
//! ## Hardware Metrics যা Google-এ দেখা হয়:
//! - **IPC (Instructions Per Cycle)**: `< 1.0` হলে সাধারণত **Cache Miss / Memory Stall** হচ্ছে!
//! - **L1/LLC Cache Misses**: Data layout (`Vec<Struct>` vs SoA) ঠিক করার সংকেত দেয়।
//! - **Branch Misprediction**: অপ্রত্যাশিত `if/else` বা unsorted ডেটায় loop।

pub fn sum_branchless_hint(data: &[i32], threshold: i32) -> i64 {
    let mut sum = 0i64;
    for &x in data {
        // Branchless conditional move (LLVM সাধারণত cmov তৈরি করে)
        sum += i64::from(x > threshold) * (x as i64);
    }
    sum
}

fn main() {
    let arr = [5, 12, 3, 20, 8, 15];
    println!("Sum > 10: {}", sum_branchless_hint(&arr, 10));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum_above_threshold() {
        assert_eq!(sum_branchless_hint(&[5, 12, 3, 20], 10), 32);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Sorted ডেটাতে `if x > threshold` প্রায় 100% branch-predicted হয়, কিন্তু random unsorted
//    ডেটাতে ~50% branch misprediction হতে পারে — যা CPU pipeline 15–20 cycle stall করে!
