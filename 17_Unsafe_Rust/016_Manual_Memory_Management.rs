//! # Manual Memory Management (ম্যানুয়াল মেমোরি ম্যানেজমেন্ট ও আল্টিমেট কন্ট্রোল)
//! 
//! এই মডিউলে আমরা `std::alloc` ব্যবহার করে হিপ মেমোরি ম্যানুয়ালি অ্যালোকেট এবং ডিঅ্যালোক্রেট করব।
//! 
//! ## Core Concepts:
//! - রাস্টের `Box`, `Vec` ইত্যাদি নিজে থেকেই মেমোরি ম্যানেজ করে। কিন্তু কাস্টম ডেটা স্ট্রাকচার তৈরির জন্য
//!   আমাদের `alloc::alloc` এবং `alloc::dealloc` সরাসরি ব্যবহার করতে হয়।

use std::alloc::{alloc, dealloc, Layout};

fn manual_memory_alloc() {
    // ৪ বাইটের একটি i32 টাইপের জন্য মেমোরি লেআউট তৈরি
    let layout = Layout::array::<i32>(1).unwrap();

    // SAFETY: layout ভ্যালিড এবং সাইজ জিরো নয়।
    unsafe {
        let ptr = alloc(layout) as *mut i32;
        if ptr.is_null() {
            panic!("Allocation failed!");
        }

        // ভ্যালু রাইট করা
        *ptr = 999;
        println!("Manually allocated value: {}", *ptr);

        // মেমোরি ডিঅ্যালোক্রেট করা (Memory Leak রোধ করতে)
        dealloc(ptr as *mut u8, layout);
        println!("Memory successfully deallocated.");
    }
}

fn main() {
    println!("=== Manual Memory Management Demo ===");
    manual_memory_alloc();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_manual_alloc() {
        let layout = Layout::from_size_align(4, 4).unwrap();
        // SAFETY: valid layout and dealloc matching alloc.
        unsafe {
            let ptr = alloc(layout) as *mut i32;
            assert!(!ptr.is_null());
            *ptr = 55;
            assert_eq!(*ptr, 55);
            dealloc(ptr as *mut u8, layout);
        }
    }
}

-- === FAANG Interview Tips & Common Pitfalls ===
// 1. Pitfall: মেমোরি লিড (Memory Leak) অথবা ডাবল ফ্রি (Double Free) করা মারাত্মক বাগ।
// 2. Interview Q: "When should you implement a custom allocator?"
//    Ans: যখন ডিফল্ট গ্লোবাল অ্যালোকেটরের পারফরম্যান্স বটলনেক তৈরি করে (যেমন হাই-ফ্রিকোয়েন্সি স্মল অবজেক্ট অ্যালোকেশন)।
