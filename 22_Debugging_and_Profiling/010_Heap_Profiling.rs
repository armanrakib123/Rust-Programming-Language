//! # 010: Heap Profiling (`dhat-rs`, `heaptrack`, `jemalloc`)
//!
//! ## Cargo.toml Setup for `dhat`:
//! ```toml
//! [dependencies]
//! dhat = "0.3"
//! ```
//!
//! ## প্রধান দিকগুলো যা Heap Profiler দিয়ে দেখা হয়:
//! 1. **Total Bytes & Blocks Allocated**: পুরো রান জুড়ে মোট কতবার `alloc` হয়েছে।
//! 2. **Peak Heap Usage (`t-gmax`)**: প্রোগ্রামের কোনো এক মুহূর্তে সর্বোচ্চ কত RAM দখল হয়েছিল।
//! 3. **At-Exit Retained Bytes (`t-end`)**: প্রোগ্রাম বন্ধের সময় যেগুলো মুক্ত হয়নি (Leaks/Statics)।

/// Allocation count কমানোর প্র্যাকটিক্যাল তুলনা: Naive Vec vs Preallocated Vec
pub fn build_strings_naive(n: usize) -> Vec<String> {
    let mut out = Vec::new(); // বারবার grow + reallocate হবে!
    for i in 0..n {
        out.push(format!("item-{}", i));
    }
    out
}

pub fn build_strings_preallocated(n: usize) -> Vec<String> {
    let mut out = Vec::with_capacity(n); // কেবল ১টি outer allocation!
    for i in 0..n {
        out.push(format!("item-{}", i));
    }
    out
}

fn main() {
    let a = build_strings_naive(100);
    let b = build_strings_preallocated(100);
    assert_eq!(a, b);
    println!("Preallocated vec capacity: {}", b.capacity());
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. High-throughput Rust সার্ভিসে default system allocator-এর বদলে `tikv-jemallocator` বা
//    `mimalloc` ব্যবহার করলে multi-threaded allocation contention অনেক কমে যায়!
