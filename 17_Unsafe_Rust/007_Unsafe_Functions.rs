//! # Unsafe Functions (আনসেফ ফাংশন তৈরি ও ব্যবহার)
//! 
//! এই মডিউলে আমরা `unsafe fn` ডিফাইন করা এবং কল করার নিয়ম শিখব।
//! 
//! ## Core Concepts:
//! - একটি ফাংশনকে `unsafe fn` হিসেবে ঘোষণা করা মানে কলারকে (caller) কিছু নির্দিষ্ট শর্ত বা প্রি-কন্ডিশন (Preconditions) পূরণ করতে হবে।
//! - `unsafe fn` এর বডির ভেতর সাধারণভাবেই আনসেফ অপারেশনগুলো করা যায়।

/// একটি আনসেফ ফাংশন যা র পয়েন্টার সেফলি প্রিন트 করে।
/// 
/// # Safety
/// কলারকে অবশ্যই নিশ্চিত করতে হবে যে `ptr` একটি ভ্যালিড এবং নন-নাল পয়েন্টার।
unsafe fn unsafe_print_ptr(ptr: *const i32) {
    // SAFETY: ফাংশন কন্ট্রাক্ট অনুযায়ী কলার ভ্যালিড পয়েন্টার পাস করেছে।
    println!("Value at ptr: {}", *ptr);
}

fn main() {
    println!("=== Unsafe Functions Demo ===");
    let num = 500;
    
    // SAFETY: num একটি স্ট্যাক ভ্যারিয়েবল এবং এর রেফারেন্স ভ্যালিড।
    unsafe {
        unsafe_print_ptr(&num as *const i32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unsafe_fn() {
        let n = 123;
        // SAFETY: n is alive and valid.
        unsafe {
            unsafe_print_ptr(&n);
        }
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Best Practice: `unsafe fn` এর ডক কমেন্টে স্পষ্টভাবে `# Safety` সেকশন থাকতে হবে যাতে কলার বুঝতে পারে কী কী শর্ত মানতে হবে।
// 2. Interview Q: "Why make a function `unsafe` instead of putting `unsafe {}` inside it?"
//    Ans: যদি ফাংশনটি এমন কোনো অপারেশন করে যার প্রি-কন্ডিশন ভায়োলেট হলে UB ঘটতে পারে, তবে সিগনেচারটি `unsafe fn` করাটাই সঠিক এপিআই ডিজাইন।
