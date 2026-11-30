//! # 015: `Cow<'a, B>` (Clone-on-Write Smart Pointer)
//!
//! `Cow` (Clone-on-Write) হলো একটি `enum`:
//! `enum Cow<'a, B: ?Sized + ToOwned> { Borrowed(&'a B), Owned(<B as ToOwned>::Owned) }`
//! এটি প্রয়োজনে ডেটাকে কোনো নতুন Heap allocation ছাড়াই borrow করে রাখে, আর কেবল **পরিবর্তন (mutate)**
//! করার দরকার হলেই ডেটা clone করে নিজের `Owned` সংস্করণ তৈরি করে।
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - String sanitization, URL escaping, Config defaults, Log parsing-এ ৯৫% ক্ষেত্রে যখন ডেটা পরিবর্তন করতে হয় না,
//!   তখন `String` allocation সম্পূর্ণ এড়িয়ে যাওয়া যায় (Zero-allocation fast path)!
//!
//! ## Complexity:
//! - Borrowed read path: O(1) time, **0 bytes heap allocation**।
//! - Mutated path (`to_mut()`): O(n) শুধু প্রথমবার clone-এর সময়; এরপর সরাসরি `Owned` মিউটেট হয়।

use std::borrow::Cow;

/// ইনপুট স্ট্রিংয়ে যদি কোনো অবাঞ্ছিত স্পেস বা '-' না থাকে, তবে এক বাইটও allocate না করে `&str` রিটার্ন করে!
/// আর পরিবর্তন দরকার হলেই কেবল নতুন `String` তৈরি করে।
fn normalize_identifier(input: &str) -> Cow<'_, str> {
    if !input.contains(' ') && !input.contains('-') {
        // Fast path: কোনো Heap allocation নেই!
        Cow::Borrowed(input)
    } else {
        // Slow path: কেবল দরকার হলেই নতুন String তৈরি
        let normalized = input.replace([' ', '-'], "_");
        Cow::Owned(normalized)
    }
}

/// আরেকটি উদাহরণ: Borrowed slice নিয়ে প্রয়োজন হলে Owned Vec-এ রূপান্তর করে আপডেট করা।
fn ensure_even_elements<'a>(nums: &'a [i32]) -> Cow<'a, [i32]> {
    if nums.iter().all(|&x| x % 2 == 0) {
        Cow::Borrowed(nums)
    } else {
        let mut owned = nums.to_vec();
        for x in &mut owned {
            if *x % 2 != 0 {
                *x += 1;
            }
        }
        Cow::Owned(owned)
    }
}

fn main() {
    // ১. Fast path (Borrowed)
    let clean = normalize_identifier("user_profile_id");
    println!(
        "Clean: '{}' (is_borrowed? {})",
        clean,
        matches!(clean, Cow::Borrowed(_))
    );

    // ২. Slow path (Owned)
    let mut dirty = normalize_identifier("user-profile id");
    println!(
        "Dirty normalized: '{}' (is_owned? {})",
        dirty,
        matches!(dirty, Cow::Owned(_))
    );

    // ৩. `to_mut()` ব্যবহার: এখন এটি Owned হওয়ায় আর পুনরায় clone হবে না
    dirty.to_mut().push_str("_v2");
    println!("Mutated via to_mut(): '{}'", dirty);

    // ৪. Slice Cow উদাহরণ
    let already_even = [2, 4, 6];
    let mixed = [1, 4, 5];
    println!("Even result: {:?}", ensure_even_elements(&already_even));
    println!("Mixed result: {:?}", ensure_even_elements(&mixed));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cow_borrowed_fast_path() {
        let res = normalize_identifier("alpha_123");
        assert!(matches!(res, Cow::Borrowed("alpha_123")));
    }

    #[test]
    fn test_cow_owned_slow_path() {
        let res = normalize_identifier("alpha 123");
        assert!(matches!(res, Cow::Owned(ref s) if s == "alpha_123"));
    }

    #[test]
    fn test_cow_to_mut_clones_borrowed() {
        let mut cow = Cow::Borrowed("hello");
        cow.to_mut().push_str(" world");
        assert!(matches!(cow, Cow::Owned(_)));
        assert_eq!(cow, "hello world");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. কনফিউশন সতর্কতা: `Cow` মানে "Copy-on-Write" হলেও Rust-এ এটি `Clone-on-Write`, কারণ `ToOwned` যেকোনো
//    টাইপ (যেমন `str -> String`, `[T] -> Vec<T>`, `Path -> PathBuf`) নিয়ে কাজ করে।
// ২. `Cow<'static, str>` স্ট্রাক্টে ফিল্ড হিসেবে রাখলে সেটি string literal (`"default"`) কে কোনো allocation
//    ছাড়াই রাখতে পারে এবং runtime-এ তৈরি `String`-কেও ধারণ করতে পারে!
// ৩. `Cow::into_owned()` কল করলে যদি Borrowed থাকে তবে clone হয়, আর Owned থাকলে zero-cost move হয়।
