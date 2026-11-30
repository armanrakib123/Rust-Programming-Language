//! # 018: Memory Profiling (হিপ ও অ্যালোকেশন প্রোফাইলিং)
//!
//! ## প্রোফাইলিং টুলস (Cargo / Linux / Production):
//! - `dhat` (`dhat-rs`): প্রতিটি heap allocation ও peak memory ব্যবহারের exact stack trace দেয়।
//! - `jemalloc` / `mimalloc`: Production-এ custom global allocator ও heap stats সংগ্রহ।
//! - `valgrind --tool=massif` / `heaptrack`: Linux-এ heap growth গ্রাফ।
//!
//! নিচের কোডে `std::alloc::GlobalAlloc` wrap করে একটি **Custom Allocation Counter** তৈরি করা হয়েছে
//! যাতে কোন ফাংশন কত বাইট allocate করছে তা মাপা যায়!

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct TrackingAllocator;

static ALLOCATED_BYTES: AtomicUsize = AtomicUsize::new(0);
static ALLOC_COUNT: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for TrackingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATED_BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: TrackingAllocator = TrackingAllocator;

fn main() {
    let before_count = ALLOC_COUNT.load(Ordering::Relaxed);
    let before_bytes = ALLOCATED_BYTES.load(Ordering::Relaxed);

    let mut v = Vec::with_capacity(128);
    v.extend(0..128);

    let after_count = ALLOC_COUNT.load(Ordering::Relaxed);
    let after_bytes = ALLOCATED_BYTES.load(Ordering::Relaxed);
    println!(
        "Vec::with_capacity(128) took {} allocation(s), {} bytes",
        after_count - before_count,
        after_bytes - before_bytes
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_with_capacity_single_alloc() {
        let c0 = ALLOC_COUNT.load(Ordering::Relaxed);
        let mut v = Vec::with_capacity(64);
        for i in 0..64 {
            v.push(i);
        }
        let c1 = ALLOC_COUNT.load(Ordering::Relaxed);
        assert_eq!(c1 - c0, 1);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Production-এ `println!` নিজেরাও heap allocate করতে পারে, তাই custom `GlobalAlloc`-এর ভেতর
//    কখনো `println!` বা `Vec` ব্যবহার করবেন না (infinite recursion -> stack overflow)!
