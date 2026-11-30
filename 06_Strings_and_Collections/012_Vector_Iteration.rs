//! # 012: Vector Iteration (`iter`, `iter_mut`, `into_iter`, `windows`, `chunks`)
//!
//! এই ফাইলে `Vec<T>`-এর ওপর ৩ ধরনের iteration এবং `windows` / `chunks` / `enumerate` ব্যবহার দেখানো হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - Rust-এর Iterators হলো **Zero-cost abstraction**: compiler bounds check সরিয়ে C-এর মতো SIMD/loop vectorization করে!
//! - `iter()`, `iter_mut()`, `into_iter()`-এর Ownership পার্থক্য না বুঝলে Borrow Checker error আসে।
//!
//! ## Core Concepts:
//! - `.iter()` -> Yields `&T` (Immutable borrow, Vec অক্ষত থাকে)।
//! - `.iter_mut()` -> Yields `&mut T` (In-place modification)।
//! - `.into_iter()` -> Yields `T` (Vec consumed/moved হয়)।
//! - `.windows(k)` / `.chunks(k)`: Sliding window ও batch processing-এর জন্য অসাধারণ।

/// Sliding windows ব্যবহার করে monotonic increasing subarray কিনা পরীক্ষা
pub fn is_strictly_increasing(nums: &[i32]) -> bool {
    // windows(2) প্রতিটি সংলগ্ন জোড়া &[a, b] দেয়—কোনো index out-of-bounds ঝুঁকি নেই!
    nums.windows(2).all(|w| w[0] < w[1])
}

/// বড় dataset-কে fixed-size batch-এ ভাগ করে প্রতি batch-এর যোগফল বের করা
pub fn sum_in_batches(nums: &[i32], batch_size: usize) -> Vec<i32> {
    if batch_size == 0 {
        return Vec::new();
    }
    nums.chunks(batch_size)
        .map(|chunk| chunk.iter().sum())
        .collect()
}

fn main() {
    let mut scores = vec![10, 20, 30, 40];

    // ১. Immutable iteration (`&v` মানেই `v.iter()`)
    print!("Immutable read: ");
    for s in &scores {
        print!("{} ", s);
    }
    println!();

    // ২. Mutable iteration (`&mut v` মানেই `v.iter_mut()`)
    for s in &mut scores {
        *s += 5; // প্রতিটিতে ৫ যোগ
    }
    println!("After +5: {:?}", scores);

    // ৩. Index সহ iteration (`enumerate`)
    for (idx, val) in scores.iter().enumerate() {
        println!("Index {} -> {}", idx, val);
    }

    // ৪. `windows` এবং `chunks`
    println!("Strictly increasing? {}", is_strictly_increasing(&scores));
    println!("Batch sums (size 2): {:?}", sum_in_batches(&scores, 2));

    // ৫. Consuming iteration (`into_iter`): Vec-এর ownership move হয়
    let owned_names = vec![String::from("Alice"), String::from("Bob")];
    let upper: Vec<String> = owned_names
        .into_iter()
        .map(|name| name.to_uppercase())
        .collect();
    println!("Consumed & transformed: {:?}", upper);
    // println!("{:?}", owned_names); // Compile Error: owned_names moved!
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_strictly_increasing() {
        assert!(is_strictly_increasing(&[1, 3, 5, 9]));
        assert!(!is_strictly_increasing(&[1, 3, 3, 5]));
        assert!(is_strictly_increasing(&[42]));
        assert!(is_strictly_increasing(&[]));
    }

    #[test]
    fn test_sum_in_batches() {
        assert_eq!(sum_in_batches(&[1, 2, 3, 4, 5], 2), vec![3, 7, 5]);
        assert_eq!(sum_in_batches(&[1, 2], 0), Vec::<i32>::new());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `for i in 0..vec.len()` লিখে `vec[i]` করার চেয়ে `vec.iter()` বা `vec.windows(2)` ব্যবহার করুন:
//    এতে bounds checking বাদ পড়ে এবং code আরও নিরাপদ ও দ্রুত হয়।
// 2. `chunks_exact(k)` ব্যবহার করলে remainder আলাদাভাবে `.remainder()` দিয়ে পাওয়া যায়, যা SIMD বা
//    fixed-block crypto/hashing অ্যালগরিদমে খুব কার্যকর।
// 3. `for x in vec` সরাসরি লিখলে তা `into_iter()` কল করে Vec-কে consume করে ফেলে; পরবর্তীতে Vec
//    দরকার হলে সবসময় `for x in &vec` লিখুন।
