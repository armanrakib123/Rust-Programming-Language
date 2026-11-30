//! # Implementing `Sync` Manually (সিংক ট্রেইটের ম্যানুয়াল ইমপ্লিমেন্টেশন)
//! 
//! এই মডিউলে আমরা শিখব কীভাবে কাস্টম স্ট্রাকচারের জন্য `Sync` ট্রেইট ম্যানুয়ালি ইমপ্লিমেন্ট করতে হয়।
//! 
//! ## Core Concepts:
//! - `Sync` ট্রেইট নির্দেশ করে যে টাইপটি একাধিক থ্রেড থেকে একই সাথে নিরাপদে শেয়ার করা যায় (অর্থাৎ `&T` হলো `Send`).
//! - যদি কোনো টাইপে ইন্টারনাল মিউটেবিলিটি বা র পয়েন্টার থাকে যা থ্রেড-সেফ, তবে `unsafe impl Sync` দিতে হয়।

struct SharedCounter {
    value: std::cell::UnsafeCell<i32>,
}

// SAFETY: আমরা গ্যারান্টি দিচ্ছি যে SharedCounter-এর এক্সেস এক্সটার্নাল লকিং বা অ্যাটমিক মেকানিজম দিয়ে কন্ট্রোল করা হবে।
unsafe impl Sync for SharedCounter {}

fn main() {
    println!("=== Implementing Sync Manually Demo ===");
    let counter = SharedCounter { value: std::cell::UnsafeCell::new(0) };
    
    // SAFETY: Single-threaded demonstration of UnsafeCell access.
    unsafe {
        *counter.value.get() = 42;
        println!("SharedCounter value: {}", *counter.value.get());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_sync<T: Sync>() {}

    #[test]
    fn test_counter_sync() {
        assert_sync::<SharedCounter>();
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Pitfall: `T` যদি `Send` না হয়, তবে `Sync` ইমপ্লিমেন্ট করা বিপজ্জনক হতে পারে কারণ `&T` তখন `Send` হওয়া উচিত নয়।
// 2. Interview Q: "What is the relationship between Send and Sync?"
//    Ans: `T` is `Sync` if and only if `&T` is `Send`.
