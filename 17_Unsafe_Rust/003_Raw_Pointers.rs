//! # Raw Pointers in Rust (র পয়েন্টার পরিচিতি)
//! 
//! এই মডিউলে আমরা জানব `*const T` এবং `*mut T` র পয়েন্টারগুলোর সাথে সি (C) ভাষার পয়েন্টারের মিল ও অমিল।
//! 
//! ## Core Concepts:
//! - র পয়েন্টারগুলো রাস্টের বোরো চেকার (Borrow Checker) রুলস মেনে চলে না।
//! - এগুলি নাল (`null`) হতে পারে।
//! - এগুলি সঠিকভাবে অ্যালাইনড (properly aligned) নাও হতে পারে।
//! - এদের কোনো অটোমেটিক ড্রপ (automatic drop) বা ডিঅ্যালোকেশন গ্যারান্টি নেই।

/// র পয়েন্টারের নাল চেক এবং মেমোরি অ্যাড্রেস প্রিন트 করার ডেমো।
fn inspect_raw_pointer() {
    let address = 0x0123_4567_usize;
    let ptr = address as *const i32;

    // র পয়েন্টার নাল চেক করার জন্য `.is_null()` মেথড ব্যবহার করা যায়।
    if ptr.is_null() {
        println!("Pointer is null!");
    } else {
        println!("Pointer address: {:p}", ptr);
    }
}

fn main() {
    println!("=== Raw Pointers Demo ===");
    inspect_raw_pointer();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_null_pointer() {
        let p: *const i32 = std::ptr::null();
        assert!(p.is_null());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Pitfall: নাল পয়েন্টার ডি-অ্যারেফারেন্স করা হলো সবচেয়ে বড় Undefined Behavior (UB)।
// 2. Interview Q: "Why use raw pointers instead of references?"
//    Ans: রিং বা গ্রাফ ডেটা স্ট্রাকচার (où self-referential structs) তৈরির জন্য এবং C ইন্টারঅপারেবিলিটির জন্য।
