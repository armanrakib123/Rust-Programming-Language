//! # `Deref` ও `DerefMut` Traits (`std::ops::{Deref, DerefMut}`)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Smart Pointers (`Box<T>`, `Rc<T>`, `Arc<T>`, `MutexGuard<T>`, `String -> str`, `Vec<T> -> [T]`)
//!   কীভাবে কাজ করে তা বোঝার মূল চাবিকাঠি হলো `Deref` ও Deref Coercion।
//! - Deref Coercion compile time-এ `&String`-কে `&str`-এ এবং `&Box<T>`-কে `&T`-তে রূপান্তর করে।
//!
//! Core Concepts:
//! - `Deref` শুধু Smart Pointer বা transparent wrapper-এর জন্য ব্যবহার করা উচিত।
//! - Anti-pattern Warning: Rust-এ OOP inheritance simulate করার জন্য সাধারণ struct-এ `Deref`
//!   implement করা একটি পরিচিত ভুল (Code Smell)।
//! - `DerefMut` তখনই implement করা যায় যখন `Deref` থাকে এবং exclusive `&mut` access নিরাপদ।
//!
//! Time & Space Complexity:
//! - Deref coercion compile-time resolution (`O(1)` runtime pointer dereference)।

use std::ops::{Deref, DerefMut};

/// একটি Custom Smart Pointer / Tracked Wrapper যা কতবার access করা হলো তা গুনতে না পারলেও
/// metadata (যেমন tag) ধরে রাখে এবং `T`-তে transparent access দেয়।
#[derive(Debug)]
pub struct LabeledBox<T> {
    label: &'static str,
    inner: T,
}

impl<T> LabeledBox<T> {
    pub fn new(label: &'static str, inner: T) -> Self {
        Self { label, inner }
    }

    /// Associated function (method নয়!) যাতে `T`-এর কোনো `label()` method-এর সাথে সংঘর্ষ না হয়।
    /// Smart pointer API-তে (যেমন `Box::into_inner`, `Arc::clone`) এই নিয়মটি মানা হয়!
    pub fn get_label(wrapper: &Self) -> &'static str {
        wrapper.label
    }
}

impl<T> Deref for LabeledBox<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl<T> DerefMut for LabeledBox<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

fn print_str_slice(s: &str) {
    println!("Slice length={}, content='{}'", s.len(), s);
}

fn main() {
    let mut wrapped = LabeledBox::new("config-name", String::from("prod-cluster"));

    // Deref Coercion Chain: &LabeledBox<String> -> &String -> &str!
    // Compiler স্বয়ংক্রিয়ভাবে দুইবার `deref()` প্রয়োগ করে।
    print_str_slice(&wrapped);

    // DerefMut-এর কারণে সরাসরি `String`-এর mutable method `push_str` কল করা যাচ্ছে
    wrapped.push_str("-v2");
    print_str_slice(&wrapped);

    // Associated function দিয়ে wrapper-এর metadata পড়া
    println!("Label: {}", LabeledBox::get_label(&wrapped));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deref_coercion_chain() {
        let boxed = LabeledBox::new("vec", vec![10, 20, 30]);
        // &LabeledBox<Vec<i32>> -> &Vec<i32> -> &[i32]
        assert_eq!(boxed.len(), 3);
        assert_eq!(boxed.first(), Some(&10));
    }

    #[test]
    fn test_deref_mut() {
        let mut boxed = LabeledBox::new("counter", 5i32);
        *boxed += 10;
        assert_eq!(*boxed, 15);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Method Resolution Conflict: Smart pointer-এ (`Arc`, `Box`, `MutexGuard`) সাধারণত
//    `&self` method রাখা হয় না, বরং `Arc::strong_count(&a)`-এর মতো associated function রাখা হয়,
//    যাতে inner `T`-এর method shadow না হয়ে যায়।
// 2. `Deref` vs Inheritance: শুধুমাত্র smart pointers বা newtype wrapper যেগুলো logically
//    `Target`-এর মতো আচরণ করে, সেগুলোতেই `Deref` ব্যবহার করুন—অন্যত্র composition ব্যবহার করুন।
// 3. `Deref` ফাংশন কখনো panic বা fail হওয়া উচিত নয়।
