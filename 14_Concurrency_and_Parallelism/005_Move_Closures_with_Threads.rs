//! # 005: Move Closures with Threads (`move` ক্লোজার ও Ownership Transfer)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! Rust-এ একটি closure বাইরের variable-কে তিনটি উপায়ে capture করতে পারে:
//! immutable borrow (`&T`), mutable borrow (`&mut T`), অথবা ownership transfer (`move` / `T`)।
//! যেহেতু `thread::spawn` একটি `'static` thread তৈরি করে, compiler গ্যারান্টি চায় যে
//! thread-টির হাতে থাকা data কখনোই parent stack frame ধ্বংস হওয়ার কারণে invalid হবে না।
//! তাই `move` keyword ব্যবহার করে heap/stack data-এর ownership নতুন thread-এ transfer করতে হয়।
//!
//! ## Core Concepts:
//! - **`move || ...`**: Closure-এ ব্যবহৃত বাইরের সব variable-এর ownership closure-এর ভেতরে নিয়ে নেয়।
//! - **Partial Move vs Full Capture**: Struct-এর কোনো একটি field move করলে শুধু সেই field-ই move হয়
//!   (Rust 2021 Edition disjoint capture rules অনুযায়ী)।
//! - **Move + Clone Pattern**: একাধিক thread-এ একই read-only data পাঠাতে হলে `Arc::clone` বা
//!   data clone করে `move` closure-এ দেওয়া হয়।

use std::thread;

#[derive(Debug, Clone)]
struct JobConfig {
    region: String,
    retries: u8,
}

/// একাধিক thread-এ আলাদা আলাদা owned payload পাঠিয়ে parallel processing করে।
fn process_batches_with_move(batches: Vec<Vec<i32>>, config: JobConfig) -> Vec<i32> {
    let mut handles = Vec::with_capacity(batches.len());

    for (idx, batch) in batches.into_iter().enumerate() {
        // প্রতিটি iteration-এ `config` clone করে একটি local owned copy তৈরি করা হচ্ছে,
        // যাতে `move` closure মূল `config`-কে প্রথম iteration-এই consume না করে ফেলে।
        let thread_config = config.clone();

        let handle = thread::spawn(move || {
            // `batch` এবং `thread_config`-এর ownership এখন এই thread-এর কাছে
            println!(
                "Worker {} running in region '{}' (retries: {})",
                idx, thread_config.region, thread_config.retries
            );
            batch.into_iter().sum::<i32>()
        });
        handles.push(handle);
    }

    // `config` এখনো main thread-এ valid আছে কারণ আমরা প্রতিবার clone দিয়েছি
    println!("Main thread still owns config: {:?}", config);

    handles.into_iter().map(|h| h.join().unwrap()).collect()
}

/// Copy types (`i32`, `usize`, `bool`) বনাম Non-Copy types (`String`, `Vec`) কীভাবে `move`-এ আচরণ করে।
fn demonstrate_copy_vs_move() {
    let copy_num: i32 = 100; // Copy trait আছে
    let owned_text = String::from("FAANG-Scale"); // Heap-allocated, Copy নয়

    let h = thread::spawn(move || {
        // `copy_num` bitwise copy হয়েছে, `owned_text` move হয়েছে
        println!("Inside thread -> num: {}, text: {}", copy_num, owned_text);
    });

    // `copy_num` এখনো এখানে ব্যবহার করা যাবে!
    println!("Outside thread -> copy_num is still usable: {}", copy_num);
    // কিন্তু `println!("{}", owned_text)` এখানে লিখলে compile error দেবে (value borrowed after move)!

    h.join().unwrap();
}

fn main() {
    demonstrate_copy_vs_move();

    let cfg = JobConfig {
        region: String::from("us-central1"),
        retries: 3,
    };
    let batches = vec![vec![1, 2, 3], vec![10, 20], vec![100]];
    let sums = process_batches_with_move(batches, cfg);
    println!("Batch sums: {:?}", sums);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process_batches_with_move() {
        let cfg = JobConfig {
            region: String::from("ap-south1"),
            retries: 2,
        };
        let batches = vec![vec![5, 5], vec![1, 2, 3, 4]];
        let sums = process_batches_with_move(batches, cfg);
        assert_eq!(sums, vec![10, 10]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Borrow Checker Intuition: যদি `move` না দেন, তবে closure বাইরের variable-কে borrow (`&T`) করবে।
//    `thread::spawn` `'static` চায়, তাই compiler বলবে: "closure may outlive the current function"।
// 2. Cost Awareness: বড় `Vec` বা `String` প্রতিটি thread-এর জন্য `clone()` করলে heap memory ও CPU নষ্ট হয়;
//    read-only sharing-এর জন্য `Arc<T>` ব্যবহার করা উচিত।
// 3. Rust 2021 Edition-এ disjoint capture থাকায় `move` না দিলে শুধু ব্যবহৃত field-ই capture হয়,
//    তবে `move` দিলে পুরো ব্যবহৃত binding-ই move হয়ে যায়।
