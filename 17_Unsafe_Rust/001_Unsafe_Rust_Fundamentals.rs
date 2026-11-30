//! # Unsafe Rust Fundamentals (আনসেফ রাস্ট বেসিকস)
//! 
//! এই মডিউলে আমরা জানব কেন Rust-এ `unsafe` ব্লক প্রয়োজন এবং এটি কী কী সুপারপাওয়ার দেয়।
//! 
//! ## FAANG / Google Software Engineering Perspective:
//! Google-এর কোটি কোটি লাইনের Chromium এবং Android কোডবেসে Memory Safety অত্যন্ত গুরুত্বপূর্ণ।
//! Rust-এর Safe subset কম্পাইলার লেভেলে Undefined Behavior (UB) আটকায়। কিন্তু কিছু ক্ষেত্রে
//! (যেমন: লো-লেভেল হার্ডওয়্যার ইন্টারঅ্যাকশন, কাস্টম ডেটা স্ট্রাকচার, এফএফআই) কম্পাইলারের চেক বাইপাস করতে হয়।
//! `unsafe` মানে এই নয় যে কোডটি অনিরাপদ বা ভুল; এর মানে হলো ডেভলপার কম্পাইলারকে গ্যারান্টি দিচ্ছে যে
//! সে নিজেই মেমোরি সেফটি ইনভ্যারিয়েন্ট (Memory Safety Invariants) বজায় রাখবে।
//! 
//! ## Unsafe Superpowers (৫টি প্রধান কাজ):
//! 1. Dereferencing raw pointers (`*const T`, `*mut T`).
//! 2. Calling unsafe functions or foreign functions (FFI).
//! 3. Implementing unsafe traits (`Send`, `Sync`).
//! 4. Accessing or mutating mutable static variables.
//! 5. Accessing fields of a `union`.

/// রাস্টের ভাষায় একটি র ম্যাটার পয়েন্টার ডিমোন্ট্রেশন।
/// এখানে আমরা সেফ পয়েন্টার থেকে র পয়েন্টার তৈরি করছি এবং unsafe ব্লকে তা ডি-অ্যারেফারেন্স করছি।
fn demonstrate_raw_pointer() {
    let mut num: i32 = 42;

    // Immutable raw pointer এবং mutable raw pointer তৈরি
    let r1: *const i32 = &num as *const i32;
    let r2: *mut i32 = &mut num as *mut i32;

    // SAFETY: r1 এবং r2 উভয়ই ভ্যালিড মেমোরি লোকেশন পয়েন্ট করছে এবং ডেটা লাইভ রয়েছে।
    unsafe {
        println!("Raw pointer r1 value: {}", *r1);
        
        // মিউটেবল পয়েন্টার দিয়ে ভ্যালু পরিবর্তন
        *r2 = 100;
        println!("Raw pointer r2 modified value: {}", *r2);
    }
}

fn main() {
    println!("=== Unsafe Rust Fundamentals Demo ===");
    demonstrate_raw_pointer();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unsafe_fundamentals() {
        let mut x = 10;
        let ptr = &mut x as *mut i32;
        // SAFETY: ptr points to a valid local variable x within its stack frame.
        unsafe {
            *ptr += 15;
        }
        assert_eq!(x, 25);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Pitfall: র পয়েন্টার তৈরির সময় (যেমন: `&x as *const i32`) কোনো `unsafe` ব্লক লাগে না।
//    কিন্তু র পয়েন্টার *ডি-অ্যারেফারেন্স* করতে অবশ্যই `unsafe` ব্লক লাগবে।
// 2. Interview Q: "Does `unsafe` turn off the borrow checker?"
//    Ans: না! বোরো চেকার এবং লাইফটাইম রুলস এখনও পুরোপুরি সক্রিয় থাকে। `unsafe` শুধু ৫টি নির্দিষ্ট কাজের অনুমতি দেয়।
