//! # 003: Thread Spawn & Scoped Threads (`std::thread::spawn` এবং `std::thread::scope`)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! `thread::spawn` সবসময় `'static` lifetime দাবি করে, কারণ spawned thread parent function-এর চেয়ে
//! বেশি সময় বাঁচতে পারে। কিন্তু অনেক সময় আমাদের শুধু local stack data borrow করে parallel কাজ করে
//! আবার ফিরে আসা দরকার (যেমন array-এর দুই অর্ধেক process করা)। Rust 1.63-এর `thread::scope`
//! কোনো heap allocation বা `Arc` ছাড়াই নিরাপদে stack references borrow করার সুযোগ দেয়!
//!
//! ## Core Concepts:
//! - **`thread::spawn` (`'static` bound)**: Spawned thread detached হতে পারে, তাই borrowed reference নেওয়া যায় না।
//! - **`thread::scope`**: Scope শেষ হওয়ার আগেই সব child threads join হয়ে যায় (guaranteed by Rust),
//!   তাই local variables safely borrow করা যায় (zero-cost abstraction)।

use std::thread;

/// Standard `thread::spawn` ব্যবহার করে owned data নিয়ে কাজ করা।
fn spawn_with_owned_data(numbers: Vec<i32>) -> i32 {
    // `numbers`-এর ownership নতুন thread-এ move হয়ে যাচ্ছে
    let handle = thread::spawn(move || numbers.iter().sum());
    handle.join().expect("Worker panicked")
}

/// `thread::scope` ব্যবহার করে local slice-কে কোনো `Arc` বা clone ছাড়াই parallel process করা।
fn parallel_sum_with_scope(data: &[i32]) -> i32 {
    if data.is_empty() {
        return 0;
    }
    let mid = data.len() / 2;
    let (left, right) = data.split_at(mid);

    // `thread::scope` block-এর ভেতরের সব scoped thread block শেষ হওয়ার আগে automatically join হয়
    thread::scope(|s| {
        let left_handle = s.spawn(|| {
            // এখানে `left` (&[i32]) সরাসরি stack থেকে borrow করা হয়েছে, কোনো `Arc` লাগেনি!
            left.iter().sum::<i32>()
        });
        let right_handle = s.spawn(|| right.iter().sum::<i32>());

        left_handle.join().unwrap() + right_handle.join().unwrap()
    })
}

/// `thread::scope` ব্যবহার করে mutable disjoint slices একসাথে modify করা।
fn parallel_double_in_place(data: &mut [i32]) {
    let mid = data.len() / 2;
    let (left, right) = data.split_at_mut(mid);

    thread::scope(|s| {
        s.spawn(|| {
            for x in left.iter_mut() {
                *x *= 2;
            }
        });
        s.spawn(|| {
            for x in right.iter_mut() {
                *x *= 2;
            }
        });
    }); // Scope exit হওয়ার আগে দুটি thread-ই guaranteed join হবে
}

fn main() {
    let owned = vec![1, 2, 3, 4, 5];
    println!("Owned spawn sum: {}", spawn_with_owned_data(owned));

    let stack_data = [10, 20, 30, 40, 50, 60];
    println!("Scoped borrow sum: {}", parallel_sum_with_scope(&stack_data));

    let mut mutable_data = vec![1, 2, 3, 4, 5, 6];
    parallel_double_in_place(&mut mutable_data);
    println!("After parallel double in place: {:?}", mutable_data);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scoped_sum_various_sizes() {
        assert_eq!(parallel_sum_with_scope(&[]), 0);
        assert_eq!(parallel_sum_with_scope(&[7]), 7);
        assert_eq!(parallel_sum_with_scope(&[1, 2, 3, 4, 5]), 15);
    }

    #[test]
    fn test_parallel_double_in_place() {
        let mut arr = vec![1, -2, 3, 0, 5];
        parallel_double_in_place(&mut arr);
        assert_eq!(arr, vec![2, -4, 6, 0, 10]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Interview Favorite: "কেন `thread::spawn` local reference নিতে দেয় না, কিন্তু `thread::scope` দেয়?"
//    উত্তর: `thread::spawn`-এ caller `join()` না করেই `JoinHandle` drop করতে পারে (detached thread),
//    ফলে dangling pointer তৈরি হতো। `thread::scope` নিশ্চিত করে যে scope শেষ হওয়ার আগে সব child thread
//    terminate/join হবে, তাই lifetime `'scope` নিরাপদ।
// 2. Pitfall: `thread::scope`-এর ভেতর explicit `join()` না করলেও scope শেষে auto-join হয়,
//    তবে return value বা panic আগে ধরতে চাইলে explicit `join()` কল করা ভালো।
