//! # Topic: `for` Loops (`for` লুপ ও Iterator Consumption)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এ C-style `for (int i = 0; i < n; i++)` নেই; এর বদলে `for item in collection`
//!   ব্যবহার হয়, যা `IntoIterator` trait-এর ওপর কাজ করে এবং bounds-check-এর ঝুঁকি দূর করে।
//! - `.iter()`, `.iter_mut()`, এবং `.into_iter()`-এর পার্থক্য না জানলে Ownership error হয়।
//!
//! ## Core Concepts:
//! - `.iter()` -> `&T` (Immutable borrow, collection অক্ষত থাকে)
//! - `.iter_mut()` -> `&mut T` (Mutable borrow, মান পরিবর্তন করা যায়)
//! - `.into_iter()` (বা `for x in vec`) -> `T` (Ownership move হয়!)
//! - `.enumerate()`, `.rev()`, `.step_by()` (Zero-cost abstractions)

/// Immutable borrow দিয়ে max element খুঁজে বের করে (O(N) time, O(1) space)।
pub fn find_max(nums: &[i32]) -> Option<i32> {
    let mut max_val = *nums.first()?;
    for &num in nums.iter().skip(1) {
        if num > max_val {
            max_val = num;
        }
    }
    Some(max_val)
}

/// Mutable borrow দিয়ে প্রতিটি সংখ্যাকে দ্বিগুণ করে in-place-এ।
pub fn double_in_place(nums: &mut [i32]) {
    for num in nums.iter_mut() {
        *num *= 2;
    }
}

/// `.enumerate()` ব্যবহার করে index ও value একসাথে প্রসেস করে।
pub fn two_sum_pairs(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    for (i, &a) in nums.iter().enumerate() {
        for (j, &b) in nums.iter().enumerate().skip(i + 1) {
            if a + b == target {
                return Some((i, j));
            }
        }
    }
    None
}

fn main() {
    let mut scores = vec![10, 25, 15, 40];

    // 1. Immutable iteration (&scores হলো scores.iter()-এর সংক্ষিপ্ত রূপ)
    for (idx, val) in scores.iter().enumerate() {
        println!("scores[{}] = {}", idx, val);
    }

    // 2. Mutable iteration (&mut scores)
    double_in_place(&mut scores);
    println!("Doubled: {:?}", scores);

    // 3. Reverse ও Step iteration
    print!("Countdown: ");
    for n in (1..=5).rev() {
        print!("{} ", n);
    }
    println!();

    // 4. Ownership move (into_iter)
    let names = vec![String::from("Alice"), String::from("Bob")];
    for name in names {
        println!("Owned name consumed: {}", name);
    }
    // এখানে `names` আর ব্যবহার করা যাবে না কারণ এর ownership move হয়ে গেছে!

    println!("Max in [3, 9, 2]: {:?}", find_max(&[3, 9, 2]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_max() {
        assert_eq!(find_max(&[]), None);
        assert_eq!(find_max(&[-5, -1, -10]), Some(-1));
    }

    #[test]
    fn test_double_in_place() {
        let mut v = vec![1, 2, 3];
        double_in_place(&mut v);
        assert_eq!(v, vec![2, 4, 6]);
    }

    #[test]
    fn test_two_sum_pairs() {
        assert_eq!(two_sum_pairs(&[2, 7, 11, 15], 9), Some((0, 1)));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Accidental Move in `for`: `for x in vec` লিখলে `vec` consume হয়ে যায়। লুপের পরেও
//    ভেক্টর দরকার হলে `for x in &vec` বা `for x in vec.iter()` ব্যবহার করুন।
// 2. Bounds Check Elimination: `for i in 0..arr.len() { arr[i] }` লেখার চেয়ে
//    `for &item in &arr` লেখা বেশি দ্রুত কারণ LLVM-কে প্রতিবার bounds check করতে হয় না।
// 3. Reverse Range Trap: `(5..1)` খালি range! উল্টো গণনা করতে `(1..5).rev()` লিখুন।
