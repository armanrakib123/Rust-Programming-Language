//! # Topic: Mutable Reference Restrictions (মিউটেবল রেফারেন্স-এর সীমাবদ্ধতা ও সমাধান)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - একটি ভেরিয়েবলের একের অধিক `&mut` reference একসাথে থাকতে পারে না, এবং `&mut`
//!   থাকা অবস্থায় কোনো `&` ও থাকতে পারে না।
//! - কিন্তু বাস্তব অ্যালগরিদমে (যেমন Merge Sort, QuickSort partition, বা অ্যারের দুই প্রান্ত
//!   swap করা) একই slice-এর দুইটি ভিন্ন অংশ একসাথে mutate করতে হয়!
//! - Rust কীভাবে `split_at_mut` বা index-based access দিয়ে এটি নিরাপদভাবে সমাধান করে তা
//!   FAANG ইন্টারভিউতে প্রায়ই আসে।
//!
//! ## Core Concepts:
//! - Exclusive `&mut T` restriction (কেন compiler `&mut arr[0]` ও `&mut arr[1]` একসাথে দেয় না)
//! - `slice::split_at_mut(mid)`: একটি slice-কে দুইটি non-overlapping `&mut [T]`-তে ভাগ করে!
//! - `Cell::from_mut` / index swapping (`slice.swap(i, j)`)

/// একই ভেক্টরের দুইটি ভিন্ন element নিরাপদভাবে swap করে (কোনো unsafe ছাড়াই)।
pub fn swap_two_indices(data: &mut [i32], i: usize, j: usize) -> Result<(), &'static str> {
    if i >= data.len() || j >= data.len() {
        return Err("Index out of bounds");
    }
    if i == j {
        return Ok(());
    }

    // নিচের মতো দুটো &mut সরাসরি নেওয়া যায় না (compile error: cannot borrow `*data` as mutable twice):
    // let a = &mut data[i];
    // let b = &mut data[j];

    // সমাধান ১: `split_at_mut` দিয়ে slice-কে দুইটি disjoint mutable অংশে ভাগ করা!
    let (low, high) = if i < j { (i, j) } else { (j, i) };
    let (left, right) = data.split_at_mut(high);
    std::mem::swap(&mut left[low], &mut right[0]);
    Ok(())
}

/// Merge Sort / Partition style: বাম ও ডান অর্ধেক একসাথে স্বাধীনভাবে mutate করা।
pub fn process_halves_independently(data: &mut [i32]) {
    let mid = data.len() / 2;
    let (left_half, right_half) = data.split_at_mut(mid);

    for x in left_half.iter_mut() {
        *x += 10;
    }
    for y in right_half.iter_mut() {
        *y *= 2;
    }
}

fn main() {
    let mut numbers = vec![1, 2, 3, 4, 5, 6];
    swap_two_indices(&mut numbers, 1, 4).expect("Valid indices");
    println!("After swapping index 1 and 4: {:?}", numbers);

    process_halves_independently(&mut numbers);
    println!("After processing halves (+10 left, *2 right): {:?}", numbers);

    // Scope-ভিত্তিক sequential mutable borrow (একই সাথে নয়, পরপর)
    {
        let r1 = &mut numbers[0];
        *r1 = 99;
    } // r1 এখানে শেষ
    let r2 = &mut numbers[0];
    *r2 += 1;
    println!("Sequential &mut result at index 0: {}", numbers[0]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_swap_two_indices() {
        let mut v = vec![10, 20, 30, 40];
        assert!(swap_two_indices(&mut v, 0, 3).is_ok());
        assert_eq!(v, vec![40, 20, 30, 10]);
        assert!(swap_two_indices(&mut v, 0, 10).is_err());
    }

    #[test]
    fn test_process_halves() {
        let mut v = vec![1, 2, 3, 4];
        process_halves_independently(&mut v);
        assert_eq!(v, vec![11, 12, 6, 8]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Why Compiler Rejects `&mut v[0]` and `&mut v[1]`: Borrow checker index expression
//    (runtime value `i` এবং `j`) বিশ্লেষণ করে না যে `i != j`। পুরো `v` slice-টাই একটি
//    single resource হিসেবে mutable borrow হয়।
// 2. `split_at_mut` ও `chunks_mut`: Standard library-র ভেতরে এগুলো `unsafe` pointer math
//    দিয়ে প্রমাণিত safe abstraction দেয় — ইন্টারভিউতে এগুলোর নাম বললে দারুণ ইমপ্রেশন হয়!
// 3. `vec.push()` + Hold Reference Trap: `let first = &v[0]; v.push(5); println!("{}", first);`
//    কখনোই compile হবে না, কারণ `push` capacity বাড়ালে `v` নতুন heap memory-তে চলে যাবে
//    এবং `first` dangling হয়ে যাবে!
