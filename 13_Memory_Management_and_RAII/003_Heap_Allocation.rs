//! # 003: Heap Allocation (হিপ মেমরি, Dynamic Sizing ও Allocation Cost)
//!
//! যখন ডেটার আকার compile-time-এ অজানা (যেমন user input `String`, `Vec<T>`) বা ডেটাকে ফাংশন স্কোপের
//! বাইরে দীর্ঘদিন বাঁচিয়ে রাখতে হয়, তখন Heap ব্যবহার করা হয়।
//! Heap-এ মেমরি বরাদ্দ করতে Allocator (jemalloc / mimalloc / system malloc) ফ্রি ব্লক খুঁজে দেয়।
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - Heap allocation Stack-এর চেয়ে ১০০x পর্যন্ত ধীর হতে পারে এবং memory fragmentation ঘটায়।
//! - High-throughput সার্ভিসে অপ্রয়োজনীয় allocation (যেমন `format!`, লুপের ভেতর `Vec::new()`) কমানো
//!   P99 latency কমানোর ১ নম্বর কৌশল!
//!
//! ## Complexity:
//! - `Vec::push` (reallocation ছাড়া): O(1); Capacity শেষ হলে 2x capacity বৃদ্ধি করে copy (Amortized O(1))।

use std::mem;

/// ১. অদক্ষ উপায়: প্রতিবার রেজাল্টের জন্য নতুন Heap allocation ও Vec reallocation করে।
fn build_csv_naive(count: usize) -> String {
    let mut result = String::new(); // capacity = 0 -> বারবার reallocate হবে!
    for i in 0..count {
        if i > 0 {
            result.push(',');
        }
        // `format!` প্রতিবার একটি অস্থায়ী Heap String তৈরি করে!
        result.push_str(&format!("item_{}", i));
    }
    result
}

/// ২. Production-grade উপায়: Pre-allocation (`with_capacity`) + zero temp allocation (`write!`)।
fn build_csv_optimized(count: usize) -> String {
    use std::fmt::Write;
    // আনুমানিক সাইজ আগে থেকেই রিজার্ভ করলে মাত্র ১ বার Heap allocation হয়!
    let mut result = String::with_capacity(count * 10);
    for i in 0..count {
        if i > 0 {
            result.push(',');
        }
        let _ = write!(result, "item_{}", i);
    }
    result
}

fn main() {
    // Vec-এর Stack metadata (ptr, cap, len) মাত্র 24 bytes (64-bit সিস্টেমে)
    let mut v: Vec<i32> = Vec::new();
    println!(
        "খালি Vec: stack size={}B, len={}, capacity={}, ptr={:p}",
        mem::size_of_val(&v),
        v.len(),
        v.capacity(),
        v.as_ptr()
    );

    // Capacity growth পর্যবেক্ষণ
    let mut realloc_count = 0;
    let mut last_cap = v.capacity();
    for i in 0..100 {
        v.push(i);
        if v.capacity() != last_cap {
            realloc_count += 1;
            println!("Push #{}: নতুন capacity = {} (addr={:p})", i, v.capacity(), v.as_ptr());
            last_cap = v.capacity();
        }
    }
    println!("১০০টি push-এ মোট reallocation: {} বার", realloc_count);

    // Pre-allocation তুলনা
    let mut v_pre = Vec::with_capacity(100);
    for i in 0..100 {
        v_pre.push(i);
    }
    println!("with_capacity(100) দিলে capacity: {}", v_pre.capacity());

    assert_eq!(build_csv_naive(5), build_csv_optimized(5));
    println!("Optimized CSV: {}", build_csv_optimized(5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_naive_and_optimized_produce_identical_output() {
        assert_eq!(build_csv_naive(0), build_csv_optimized(0));
        assert_eq!(build_csv_naive(20), build_csv_optimized(20));
    }

    #[test]
    fn test_with_capacity_avoids_reallocation() {
        let mut v = Vec::with_capacity(50);
        let initial_ptr = v.as_ptr();
        for i in 0..50 {
            v.push(i);
        }
        // ৫০টি push-এর পরও ঠিকানা বদলায়নি (০টি reallocation)!
        assert_eq!(v.as_ptr(), initial_ptr);
        assert_eq!(v.capacity(), 50);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. `Vec::new()` কোনো Heap allocation করে না (capacity = 0, dangling non-null pointer ধরে রাখে)।
// ২. `vec.clear()` করলে `len` শূন্য হয় কিন্তু `capacity` (Heap buffer) থেকে যায়—অর্থাৎ লুপের ভেতর একই `Vec`
//    `clear()` করে পুনরায় ব্যবহার করলে Heap allocation শূন্যে নামানো যায়!
// ৩. `shrink_to_fit()` মেমরি কমাতে পারে, কিন্তু এটি নতুন ছোট ব্লক allocate করে copy করে—তাই ঘন ঘন কল করবেন না।
