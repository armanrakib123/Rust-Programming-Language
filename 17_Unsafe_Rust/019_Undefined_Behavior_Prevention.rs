//! # Undefined Behavior Prevention (আনডিফাইন্ড বিহেভিওর প্রিভেনশন)
//! 
//! এই মডিউলে আমরা জানব রাস্টে কী কী কারণে Undefined Behavior (UB) ঘটে এবং কীভাবে মিট্রিগেট করা যায়।
//! 
//! ## Common Causes of UB in Unsafe Rust:
//! 1. Data races (একাধিক থ্রেড থেকে মিউটেবল এক্সেস)।
//! 2. Dereferencing null or dangling pointers.
//! 3. Reading uninitialized memory (`MaybeUninit` ব্যবহার করা উচিত)।
//! 4. Violating aliasing rules (Aliasing XOR Mutability).
//! 5. Producing invalid values for primitive types (যেমন `bool` এ `3` বা `enum` এ ইনভ্যালিড ডিসক্রিমিনেটর)।

use std::mem::MaybeUninit;

fn demonstrate_maybe_uninit() {
    // নিরাপদে আনইনিশিয়ালাইজড মেমোরি হ্যান্ডেল করার জন্য MaybeUninit ব্যবহৃত হয়
    let mut val: MaybeUninit<i32> = MaybeUninit::uninit();

    // SAFETY: আমরা এখন ভ্যালু ইনিশিয়ালাইজ করছি লেখার মাধ্যমে।
    unsafe {
        val.as_mut_ptr().write(42);
        let initialized = val.assume_init();
        println!("MaybeUninit successfully initialized value: {}", initialized);
    }
}

fn main() {
    println!("=== Undefined Behavior Prevention Demo ===");
    demonstrate_maybe_uninit();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_maybe_uninit() {
        let mut m: MaybeUninit<i32> = MaybeUninit::uninit();
        // SAFETY: initializing before assume_init
        unsafe {
            m.as_mut_ptr().write(100);
            assert_eq!(m.assume_init(), 100);
        }
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Pitfall: `std::mem::uninitialized()` বর্তমানে ডেপ্রিকেটেড (Deprecated) এবং এটি সরাসরি UB ঘটায়। সবসময় `MaybeUninit` ব্যবহার করুন।
// 2. Interview Q: "What is Undefined Behavior in C/C++ and Rust?"
//    Ans: এমন এক পরিস্থিতি যার কোনো স্ট্যান্ডার্ড নিয়ম বা আচরণ নেই; কম্পাইলার অপ্টিমাইজেশনের সময় এটি অ্যাজুম করে যে UB কখনো ঘটেনি, যা প্রোগ্রামে বিশাল ক্রাশ বা সিকিউরিটি ভালনারেবিলিটি তৈরি করতে পারে।
