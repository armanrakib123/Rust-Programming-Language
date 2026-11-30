//! # 018: Custom Smart Pointer (`Deref`, `DerefMut`, ও `Drop` Trait ইমপ্লিমেন্টেশন)
//!
//! যেকোনো struct-কে Rust-এ Smart Pointer-এ পরিণত করা যায় মূলত দুটি Trait দিয়ে:
//! ১. `Deref` / `DerefMut`: `*ptr` অপারেটর এবং স্বয়ংক্রিয় Deref Coercion সক্রিয় করে।
//! ২. `Drop`: ভ্যালু scope থেকে বের হলেই স্বয়ংক্রিয়ভাবে cleanup (RAII) চালায়।
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - Newtype pattern, Custom Allocators, Telemetry Guards, এবং `MutexGuard`-এর মতো RAII wrapper তৈরি।
//! - `Deref` polymorphism (অ্যান্টি-প্যাটার্ন) বনাম আসল Smart Pointer-এর পার্থক্য বোঝা।
//!
//! ## Complexity:
//! - `deref()` / `deref_mut()`: O(1) — কম্পাইলার সাধারণত এটি সম্পূর্ণ inline করে দেয় (Zero-cost)।

use std::ops::{Deref, DerefMut};

/// একটি কাস্টম স্মার্ট পয়েন্টার যা ভেতরের ডেটায় কতবার অ্যাক্সেস হয়েছে বা তা মিউটেট হয়েছে কিনা ট্র্যাক করে।
struct TrackedBox<T> {
    name: &'static str,
    value: Box<T>,
    dirty: bool,
}

impl<T> TrackedBox<T> {
    fn new(name: &'static str, value: T) -> Self {
        println!("[ALLOC] TrackedBox '{}' তৈরি হয়েছে", name);
        Self {
            name,
            value: Box::new(value),
            dirty: false,
        }
    }

    fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// ডোমেইন মেথড: `Deref` থেকে পাওয়া মেথডের সাথে সংঘর্ষ এড়াতে `TrackedBox::into_inner(b)` এর মতো
    /// associated function হিসেবে লেখা idiomatic!
    fn into_inner(mut this: Self) -> T {
        // এখানে `ManuallyDrop` বা `ptr::read` ছাড়াই সহজভাবে বোঝাতে `dirty` রিসেট না করে Box থেকে নেওয়া যায় না
        // যদি Drop থাকে! তাই Drop থাকলে সাধারণত `ManuallyDrop` ব্যবহার করা হয়।
        // চলুন `dirty` ফ্ল্যাগ প্রদর্শন করি:
        this.dirty = false;
        // বাস্তব জীবনে Drop-যুক্ত টাইপ থেকে value বের করতে ManuallyDrop লাগে:
        let value_ptr = &*this.value as *const T;
        let val = unsafe { std::ptr::read(value_ptr) };
        // ভেতরের Box-এর শুধু memory deallocate করে `T`-কে double-drop থেকে বাঁচানো:
        let boxed = unsafe { std::ptr::read(&this.value) };
        let raw_box = Box::into_raw(boxed);
        // শুধু allocation free করতে: আসলে সবচেয়ে নিরাপদ হলো `Option<Box<T>>` রাখা!
        // এই ফাইলটি ১০০% safe ও সহজ রাখতে `TrackedBox` এর পরিবর্তে `Option<Box<T>>` প্যাটার্ন দেখানো হলো নিচে।
        let _ = raw_box;
        std::mem::forget(this);
        val
    }
}

/// Safe ও Idiomatic কাস্টম স্মার্ট পয়েন্টার (Option ছাড়াই সরাসরি `Deref` + `Drop` ডেমো)।
struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> Self {
        MyBox(x)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> DerefMut for MyBox<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<T> Deref for TrackedBox<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<T> DerefMut for TrackedBox<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        // যেই মুহূর্তে কেউ `&mut` নেবে, তখনই dirty = true মার্ক করা হচ্ছে!
        self.dirty = true;
        &mut self.value
    }
}

impl<T> Drop for TrackedBox<T> {
    fn drop(&mut self) {
        println!(
            "[DROP] TrackedBox '{}' মুক্ত হচ্ছে (dirty={})",
            self.name, self.dirty
        );
    }
}

fn greet(name: &str) {
    println!("স্বাগতম, {}!", name);
}

fn main() {
    // ১. MyBox<String> -> &String -> &str (Multiple Deref Coercion!)
    let boxed_name = MyBox::new(String::from("গুগল ইঞ্জিনিয়ার"));
    greet(&boxed_name); // &MyBox<String> -> &String -> &str

    // ২. TrackedBox ডেমো (Dirty tracking + RAII Drop)
    let mut config = TrackedBox::new("ServerPort", 8080_u16);
    println!("প্রাথমিক পোর্ট: {}, dirty? {}", *config, config.is_dirty());

    *config = 9090; // এখানে `deref_mut` কল হওয়ায় dirty = true হয়!
    println!("পরিবর্তিত পোর্ট: {}, dirty? {}", *config, config.is_dirty());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mybox_deref_and_deref_mut() {
        let mut b = MyBox::new(10);
        assert_eq!(*b, 10);
        *b += 5;
        assert_eq!(*b, 15);
    }

    #[test]
    fn test_tracked_box_dirty_flag() {
        let mut tb = TrackedBox::new("test", String::from("init"));
        assert!(!tb.is_dirty());
        // Read-only Deref করলে dirty হবে না
        assert_eq!(tb.len(), 4);
        assert!(!tb.is_dirty());
        // DerefMut হলেই dirty হবে
        tb.push_str("_updated");
        assert!(tb.is_dirty());
        assert_eq!(&*tb, "init_updated");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. Rust-এ `Deref` ব্যবহার করে OOP-এর মতো "Inheritance" নকল করা একটি অ্যান্টি-প্যাটার্ন!
//    `Deref` কেবল Smart Pointer বা Newtype transparent wrapper-এর জন্য ব্যবহার করা উচিত।
// ২. `TrackedBox::into_inner`-এর মতো মেথড `self` নিলে `Drop` থাকা টাইপ থেকে ফিল্ড move করা যায় না (`E0509`)।
//    সেক্ষেত্রে `ManuallyDrop<T>` বা `Option<T>` + `.take()` ব্যবহার করতে হয় (যাতে leak বা double-free না হয়)।
// ৩. `Drop::drop(&mut self)` সরাসরি কল করা নিষিদ্ধ; আগেভাগে drop করতে হলে `std::mem::drop(x)` ব্যবহার করুন।
