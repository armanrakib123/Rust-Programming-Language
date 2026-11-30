//! # 017: Lifetimes and Smart Pointers (স্মার্ট পয়েন্টার ও লাইফটাইম)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! যখন complex data structure (যেমন Graph, Cache, Shared Config, Async Task)-এ lifetime `'a`
//! ব্যবস্থাপনা করা খুব জটিল হয়ে যায়, তখন Smart Pointers (`Box<T>`, `Rc<T>`, `Arc<T>`, `Cow<'a, T>`,
//! `RefCell<T>`) ব্যবহার করে ownership ও lifetime-কে runtime বা shared ownership-এ রূপান্তর করা হয়।
//!
//! ## Core Concepts:
//! - **`Box<T>`**: Heap-এ ডেটা রাখে; `T: 'static` না হলে `Box<dyn Trait + 'a>` লিখতে হয়।
//! - **`Rc<T>` / `Arc<T>`**: Reference counting-এর মাধ্যমে shared ownership দেয়; ফলে `'a` annotation
//!   ছাড়াই একাধিক স্থানে ডেটা রাখা যায় (Multi-threaded হলে `Arc`)।
//! - **`Cow<'a, T>` (Clone on Write)**: পড়ার সময় zero-copy borrow (`Borrowed(&'a str)`), আর পরিবর্তন
//!   করার প্রয়োজন হলে তবেই allocate (`Owned(String)`)!
//! - **`RefCell<T>`**: Compile-time-এর বদলে runtime-এ borrow rules (`Ref<'_, T>`, `RefMut<'_, T>`) যাচাই করে।

use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

/// `Cow<'a, str>` ব্যবহার করে zero-copy optimization:
/// যদি input-এ কোনো স্পেস না থাকে, কোনো allocation ছাড়াই borrowed slice ফেরত দেয়!
fn escape_spaces<'a>(input: &'a str) -> Cow<'a, str> {
    if input.contains(' ') {
        Cow::Owned(input.replace(' ', "%20")) // কেবল প্রয়োজনেই Heap allocation
    } else {
        Cow::Borrowed(input) // Zero-copy!
    }
}

/// `Rc<RefCell<T>>` ব্যবহার করে shared mutable state (একই thread-এ) যার জন্য `'a` দরকার নেই।
struct SharedCounter {
    count: Rc<RefCell<i32>>,
}

impl SharedCounter {
    fn new(val: i32) -> Self {
        Self {
            count: Rc::new(RefCell::new(val)),
        }
    }

    fn clone_handle(&self) -> Self {
        Self {
            count: Rc::clone(&self.count),
        }
    }

    fn increment(&self) {
        // Runtime borrow check: একই সময়ে দুটি `borrow_mut()` করলে panic হবে!
        *self.count.borrow_mut() += 1;
    }

    fn get(&self) -> i32 {
        *self.count.borrow()
    }
}

/// Multi-threaded environment-এ lifetime ঝামেলা দূর করতে `Arc<T>` ব্যবহৃত হয়।
fn share_across_threads(data: Arc<String>) -> usize {
    let cloned = Arc::clone(&data);
    let handle = std::thread::spawn(move || cloned.len());
    handle.join().unwrap()
}

fn main() {
    println!("=== 017: Lifetime and Smart Pointers ===");

    let clean = escape_spaces("hello_rust");
    let dirty = escape_spaces("hello rust");
    println!("Clean (Borrowed? {}): {}", matches!(clean, Cow::Borrowed(_)), clean);
    println!("Dirty (Owned? {}): {}", matches!(dirty, Cow::Owned(_)), dirty);

    let c1 = SharedCounter::new(0);
    let c2 = c1.clone_handle();
    c1.increment();
    c2.increment();
    println!("SharedCounter value: {}", c1.get());

    let shared_cfg = Arc::new(String::from("GlobalClusterConfig"));
    println!("Arc length in thread: {}", share_across_threads(shared_cfg));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cow_zero_copy_behavior() {
        let a = escape_spaces("no_spaces");
        assert!(matches!(a, Cow::Borrowed("no_spaces")));

        let b = escape_spaces("has space");
        assert!(matches!(b, Cow::Owned(_)));
        assert_eq!(b, "has%20space");
    }

    #[test]
    fn test_rc_refcell_shared_mutation() {
        let c1 = SharedCounter::new(10);
        let c2 = c1.clone_handle();
        c1.increment();
        c2.increment();
        assert_eq!(c1.get(), 12);
    }

    #[test]
    fn test_arc_thread_share() {
        let arc = Arc::new(String::from("FAANG"));
        assert_eq!(share_across_threads(arc), 5);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `Cow<'a, str>` Google/Production API-তে প্রচুর ব্যবহৃত হয় (যেমন URL decoder, HTML escaper):
//    95% clean input-এ কোনো allocation হয় না, আর 5% dirty input-এ নির্বিঘ্নে `String` তৈরি হয়।
// 2. Common Pitfall: `RefCell`-এর `borrow_mut()` করা `RefMut` guard-টি scope-এ রেখেই আবার
//    `borrow()` কল করলে compile-time-এ নয়, runtime-এ `already mutably borrowed` panic হয়!
// 3. `Rc<T>` `Send` নয়; thread-এ পাঠাতে অবশ্যই `Arc<T>` (Atomic Reference Counting) ব্যবহার করুন।
