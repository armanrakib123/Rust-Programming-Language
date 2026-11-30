//! # Mutable Raw Pointers (`*mut T`)
//! 
//! এই মডিউলে আমরা `*mut T` মিউটেবল র পয়েন্টার নিয়ে কাজ করব।
//! 
//! ## Core Concepts:
//! - `*mut T` পয়েন্টার দিয়ে মেমোরির ডেটা পড়া এবং লেখা দুটোই করা যায়।
//! - রাস্টের সেফ রুলস অনুযায়ী একই সাথে একাধিক মিউটেবল রেফারেন্স থাকা নিষিদ্ধ, কিন্তু মিউটেবল র পয়েন্টারের ক্ষেত্রে কম্পাইলার এই গার্ড দেয় না। ডেভলপারকে নিজে ডেটা রেস (Data Race) এড়াতে হয়।

/// মিউটেবল র পয়েন্টার দিয়ে মান আপডেট করার ডেমো।
fn mutate_through_raw_pointer() {
    let mut val: i32 = 50;
    let ptr: *mut i32 = &mut val;

    // SAFETY: ptr একটি এক্সক্লুসিভ মিউটেবল লোকাল ভ্যারিয়েবলের র পয়েন্টার এবং কোনো ডেটা রেস নেই।
    unsafe {
        *ptr += 50;
        println!("Updated value via *mut i32: {}", *ptr);
    }
}

fn main() {
    println!("=== Mutable Raw Pointers Demo ===");
    mutate_through_raw_pointer();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mut_pointer_update() {
        let mut x = 200;
        let p = &mut x as *mut i32;
        // SAFETY: p is valid and exclusive.
        unsafe {
            *p = 500;
        }
        assert_eq!(x, 500);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Pitfall: একই মেমোরির ওপর একাধিক `*mut T` পয়েন্টার থেকে রাইট করলে Undefined Behavior ঘটে যদি কনকারেন্সি থাকে।
// 2. Interview Q: "How does `*mut T` differ from `&mut T`?"
//    Ans: `&mut T` বোরো চেকার দ্বারা কঠোরভাবে ইউনিকনেস গ্যারান্টি দেয়, অন্যদিকে `*mut T` তে সেই রেস্ট্রিকশন নেই।
