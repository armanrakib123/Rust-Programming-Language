//! # Trait Bounds - কম্পাইল-টাইমে জেনেরিক টাইপের সক্ষমতা সীমাবদ্ধ করা
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! C++-এর Templates-এ টাইপ কনস্ট্রেইন্ট না থাকলে (`concept`-এর আগে) এরর মেসেজ হতো শত শত লাইনের
//! unreadable টেমপ্লেট এরর। Rust-এ **Trait Bounds** কম্পাইল-টাইমে ফাংশনের **Signature Level**-েই
//! শর্ত যাচাই করে (Type Checking at Definition Site, Not Just Call Site)!
//!
//! ## Core Concepts:
//! 1. **Standard Bound Syntax**: `fn foo<T: Display>(item: &T)`
//! 2. **`impl Trait` Argument Syntax (Syntactic Sugar)**: `fn foo(item: &impl Display)`
//! 3. **`impl Trait` Return Syntax (RPIT - Return Position Impl Trait)**:
//!    কংক্রিট টাইপ (যেমন জটিল Closure বা Iterator) লুকিয়ে রাখতে `-> impl Iterator<Item = i32>`।
//! 4. **পার্থক্য (`<T: Trait>` vs `impl Trait`)**: একই টাইপের দুইটি প্যারামিটার `foo<T: Trait>(a: T, b: T)`
//!    চাইলে `<T: Trait>` বাধ্যতামূলক, এবং Turbofish `foo::<MyType>(...)` কেবল `<T: Trait>`-এ কাজ করে।

use std::fmt::Display;

/// ১. স্ট্যান্ডার্ড Trait Bound সিনট্যাক্স (`<T: PartialOrd + Copy>`)
/// দুটি আইটেম অবশ্যই **একই টাইপের** হতে হবে।
fn max_of_two<T: PartialOrd>(a: T, b: T) -> T {
    if a >= b { a } else { b }
}

/// ২. `impl Trait` আর্গুমেন্ট সিনট্যাক্স: ছোট ও সহজ ফাংশনের জন্য পরিচ্ছন্ন।
/// এখানে `a` এবং `b` ভিন্ন ভিন্ন টাইপেরও হতে পারে যদি দুটোই `Display` হয়!
fn print_pair(a: &impl Display, b: &impl Display) {
    println!("প্রথম: {} | দ্বিতীয়: {}", a, b);
}

/// ৩. Return Position `impl Trait` (RPIT): জটিল ইটারেটর টাইপ লুকিয়ে রাখা (Zero-cost)।
/// ক্লোজার বা চেইন করা `Filter<Map<...>>` টাইপ হাতে না লিখেই ফেরত দেওয়া যায়!
fn even_squares(limit: i32) -> impl Iterator<Item = i32> {
    (1..=limit).filter(|n| n % 2 == 0).map(|n| n * n)
}

/// ৪. Higher-Ranked Trait Bounds (HRTB) ছাড়া সাধারণ ফাংশন বনাম ক্লোজার বাউন্ড
fn apply_to_slice<T, F>(slice: &[T], mut op: F)
where
    F: FnMut(&T),
{
    for item in slice {
        op(item);
    }
}

fn main() {
    println!("=== Trait Bounds ডেমো ===");

    // ১. <T: PartialOrd> (Turbofish কাজ করে)
    println!("সর্বোচ্চ সংখ্যা: {}", max_of_two::<i32>(42, 99));
    println!("সর্বোচ্চ স্ট্রিং: {}", max_of_two("apple", "banana"));

    // ২. ভিন্ন টাইপের জন্য impl Display
    print_pair(&100, &"হ্যালো রাস্ট");

    // ৩. Return Position impl Iterator
    let sq: Vec<i32> = even_squares(8).collect();
    println!("১..৮ এর জোড় সংখ্যার বর্গ: {:?}", sq);

    // ৪. Closure Trait Bound (FnMut)
    let mut sum = 0;
    apply_to_slice(&[10, 20, 30], |&x| sum += x);
    println!("স্লাইসের যোগফল: {}", sum);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_max_of_two() {
        assert_eq!(max_of_two(10, 20), 20);
        assert_eq!(max_of_two(3.5, 1.2), 3.5);
    }

    #[test]
    fn test_even_squares_iterator() {
        let res: Vec<i32> = even_squares(6).collect();
        assert_eq!(res, vec![4, 16, 36]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. **RPIT Pitfall**: একটি ফাংশন থেকে `if cond { vec![1].into_iter() } else { std::iter::once(1) }`
//    এভাবে `-> impl Iterator` রিটার্ন করা যায় না! কারণ কম্পাইলারকে একটি একক (single) কংক্রিট রিটার্ন
//    টাইপ জানতে হয়। একাধিক টাইপ রিটার্ন করতে হলে `Box<dyn Iterator>` বা enum লাগবে।
// ২. `fn f(x: impl Trait, y: impl Trait)`-এ `x` এবং `y` আলাদা টাইপ হতে পারে; কিন্তু
//    `fn f<T: Trait>(x: T, y: T)`-এ `x` ও `y` একই টাইপ হতে বাধ্য।
// ৩. Turbofish (`::<Type>`) সিনট্যাক্স ব্যবহার করতে চাইলে `impl Trait` আর্গুমেন্ট ব্যবহার করবেন না।
