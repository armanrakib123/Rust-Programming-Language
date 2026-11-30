//! # 014: Coercion and Deref Coercion (ডিরেফ কোয়ার্সন ও টাইপ কনভার্শন)
//!
//! ## Core Concepts:
//! - Rust implicit numeric widening (`i32` -> `i64`) করে না, কিন্তু reference-এর ক্ষেত্রে
//!   **Deref Coercion** করে (`&String` -> `&str`, `&Vec<T>` -> `&[T]`, `&Box<T>` -> `&T`)!
//! - Deref coercion compile-time-এ নির্ধারিত হয় — runtime-এ এর কোনো cost নেই।

use std::ops::Deref;

pub struct SecretBox<T>(T);

impl<T> Deref for SecretBox<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

fn greet(name: &str) -> String {
    format!("Welcome, {}", name)
}

fn main() {
    // 1. Standard Deref Coercion: &String -> &str
    let owned = String::from("Google Engineer");
    println!("{}", greet(&owned));

    // 2. Chained Deref Coercion: &SecretBox<String> -> &String -> &str!
    let wrapped = SecretBox(String::from("Nested Deref"));
    println!("{}", greet(&wrapped));

    // 3. Mutable -> Immutable Reference Coercion
    let mut num = 10;
    let r_mut: &mut i32 = &mut num;
    let r_immut: &i32 = r_mut;
    println!("Coerced immutable ref: {}", r_immut);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chained_deref_coercion() {
        let s = SecretBox(String::from("Rust"));
        assert_eq!(greet(&s), "Welcome, Rust");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. API Design Rule: ফাংশন প্যারামিটারে `&String`-এর বদলে `&str`, এবং `&Vec<T>`-এর বদলে
//    `&[T]` নিন — তাহলে Deref Coercion-এর কারণে caller উভয়ই পাস করতে পারবে!
// 2. কখনোই সাধারণ `is-a` OOP inheritance নকল করতে `Deref` ব্যবহার করবেন না; কেবল Smart Pointer-এ দিন।
