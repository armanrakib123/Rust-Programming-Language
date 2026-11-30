//! # 010: Allocation and Deallocation (`std::alloc`, `Layout`, ও Low-Level Memory Control)
//!
//! উচ্চ-স্তরের `Box`, `Vec`, `String` সবই শেষ পর্যন্ত `std::alloc` মডিউলের Global Allocator
//! (`alloc`, `dealloc`, `realloc`, `alloc_zeroed`) এর ওপর ভিত্তি করে কাজ করে।
//! এই ফাইলে আমরা দেখব `Layout` কীভাবে size ও alignment নির্ধারণ করে এবং কীভাবে একটি
//! কাস্টম Raw Buffer নিরাপদে allocate ও `Drop`-এ deallocate করা হয়।
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - Custom Arena Allocator, Slab Allocator, বা `Vec<T>`-এর মতো ডেটা স্ট্রাকচার ভেতর থেকে কীভাবে কাজ করে।
//! - Zero-Sized Types (ZST) হ্যান্ডলিং: ZST-এর জন্য কখনো `alloc` কল করতে নেই (size == 0 হলে UB)!

use std::alloc::{self, Layout};
use std::ptr::NonNull;

/// `std::alloc` ব্যবহার করে তৈরি একটি মিনিমালিস্টিক Owned Heap Buffer (উদাহরণস্বরূপ u64 অ্যারের জন্য)।
struct RawU64Buffer {
    ptr: NonNull<u64>,
    len: usize,
    layout: Layout,
}

impl RawU64Buffer {
    fn new_zeroed(len: usize) -> Self {
        assert!(len > 0, "Zero-sized allocation এড়াতে len > 0 হতে হবে");
        // Layout::array সঠিক size (len * 8) এবং alignment (8) হিসাব করে এবং overflow চেক করে!
        let layout = Layout::array::<u64>(len).expect("Layout overflow");

        // SAFETY: layout.size() > 0 নিশ্চিত করা হয়েছে।
        let raw_ptr = unsafe { alloc::alloc_zeroed(layout) } as *mut u64;

        let ptr = NonNull::new(raw_ptr).unwrap_or_else(|| {
            // OOM (Out of Memory) হলে std-এর মতো alloc error হ্যান্ডলার কল করা
            alloc::handle_alloc_error(layout)
        });

        Self { ptr, len, layout }
    }

    fn as_slice(&self) -> &[u64] {
        // SAFETY: `ptr` valid, aligned, zero-initialized এবং `len` উপাদানের জন্য বরাদ্দকৃত।
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }

    fn as_mut_slice(&mut self) -> &mut [u64] {
        // SAFETY: `&mut self` থাকায় exclusive অ্যাক্সেস নিশ্চিত।
        unsafe { std::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
    }
}

impl Drop for RawU64Buffer {
    fn drop(&mut self) {
        // SAFETY: `self.ptr` ওই exact `self.layout` দিয়েই allocate করা হয়েছিল।
        unsafe {
            alloc::dealloc(self.ptr.as_ptr() as *mut u8, self.layout);
        }
    }
}

fn main() {
    let mut buf = RawU64Buffer::new_zeroed(4);
    println!("প্রাথমিক zeroed বাফার: {:?}", buf.as_slice());

    for (i, slot) in buf.as_mut_slice().iter_mut().enumerate() {
        *slot = (i as u64 + 1) * 100;
    }
    println!(
        "আপডেটেড বাফার: {:?}, Layout: {:?}",
        buf.as_slice(),
        buf.layout
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_raw_buffer_zero_init_and_mutation() {
        let mut buf = RawU64Buffer::new_zeroed(5);
        assert_eq!(buf.as_slice(), &[0, 0, 0, 0, 0]);
        buf.as_mut_slice()[2] = 999;
        assert_eq!(buf.as_slice()[2], 999);
    }

    #[test]
    fn test_layout_matches_size_and_align() {
        let layout = Layout::array::<u64>(10).unwrap();
        assert_eq!(layout.size(), 80);
        assert_eq!(layout.align(), 8);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. `alloc(layout)` কল করা **Undefined Behavior (UB)** যদি `layout.size() == 0` হয়!
//    এ কারণেই `Vec<()>` বা `Box<()>` (ZST) কখনো Heap-এ যায় না—বরং `NonNull::dangling()` ব্যবহার করে।
// ২. `dealloc(ptr, layout)`-এ অবশ্যই ঠিক সেই `Layout` দিতে হবে যা দিয়ে allocate করা হয়েছিল; সামান্য ভুল হলেই heap corruption!
// ৩. প্রোডাকশনে `#[global_allocator]` দিয়ে default system allocator-এর বদলে `jemalloc` বা `mimalloc`
//    বসালে multi-threaded সার্ভারে ২০-৪০% পর্যন্ত allocation throughput বাড়ানো যায়।
