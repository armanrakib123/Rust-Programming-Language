//! # 017: Smart Pointer Selection Guide (সঠিক Smart Pointer নির্বাচনের ডিসিশন ম্যাট্রিক্স)
//!
//! সিনিয়র Rust ইঞ্জিনিয়াররা অপ্রয়োজনীয় জটিলতা (যেমন সব জায়গায় `Arc<Mutex<T>>`) এড়িয়ে চলেন।
//! প্রয়োজনের ওপর ভিত্তি করে সবচেয়ে হালকা ও সঠিক Smart Pointer বেছে নেওয়াই Production-grade Rust।
//!
//! ## দ্রুত ডিসিশন গাইড:
//! ১. একক মালিকানা, Heap-এ রাখা, Recursive type বা `dyn Trait` -> `Box<T>`
//! ২. একাধিক মালিকানা (Single-thread, Read-only) -> `Rc<T>`
//! ৩. একাধিক মালিকানা (Multi-thread, Read-only) -> `Arc<T>`
//! ৪. Interior Mutability (Single-thread, `Copy` বা `take/replace`) -> `Cell<T>`
//! ৫. Interior Mutability (Single-thread, `&mut` borrow দরকার) -> `RefCell<T>`
//! ৬. একাধিক মালিক + মিউটেশন (Single-thread) -> `Rc<RefCell<T>>`
//! ৭. একাধিক মালিক + মিউটেশন (Multi-thread, General) -> `Arc<Mutex<T>>` বা Read-heavy হলে `Arc<RwLock<T>>`
//! ৮. Cycle ঠেকাতে Non-owning রেফারেন্স -> `Weak<T>` (`rc::Weak` / `sync::Weak`)
//! ৯. Borrowed নাকি Owned দরকার তা Runtime-এ নির্ধারিত হলে -> `Cow<'a, B>`

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex, RwLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Concurrency {
    SingleThread,
    MultiThread,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ownership {
    Unique,
    Shared,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mutability {
    Immutable,
    InteriorCopy,
    InteriorBorrow,
    ReadHeavy,
}

/// সিস্টেম ডিজাইনের শর্ত অনুযায়ী সঠিক Smart Pointer সুপারিশকারী ইঞ্জিন।
fn recommend_smart_pointer(
    concurrency: Concurrency,
    ownership: Ownership,
    mutability: Mutability,
) -> &'static str {
    match (concurrency, ownership, mutability) {
        (_, Ownership::Unique, Mutability::Immutable) => "Box<T> (বা সরাসরি stack/owned T)",
        (Concurrency::SingleThread, Ownership::Unique, Mutability::InteriorCopy) => "Cell<T>",
        (Concurrency::SingleThread, Ownership::Unique, Mutability::InteriorBorrow) => "RefCell<T>",
        (Concurrency::SingleThread, Ownership::Shared, Mutability::Immutable) => "Rc<T>",
        (Concurrency::SingleThread, Ownership::Shared, Mutability::InteriorCopy) => "Rc<Cell<T>>",
        (Concurrency::SingleThread, Ownership::Shared, _) => "Rc<RefCell<T>>",
        (Concurrency::MultiThread, Ownership::Shared, Mutability::Immutable) => "Arc<T>",
        (Concurrency::MultiThread, Ownership::Shared, Mutability::ReadHeavy) => "Arc<RwLock<T>>",
        (Concurrency::MultiThread, Ownership::Shared, _) => "Arc<Mutex<T>>",
        (Concurrency::MultiThread, Ownership::Unique, Mutability::ReadHeavy) => "RwLock<T>",
        (Concurrency::MultiThread, Ownership::Unique, _) => "Mutex<T> (অথবা Atomics যদি primitive হয়)",
    }
}

fn main() {
    let scenarios = [
        (
            "১. Recursive AST Node",
            Concurrency::SingleThread,
            Ownership::Unique,
            Mutability::Immutable,
        ),
        (
            "২. Single-thread Shared Graph Node",
            Concurrency::SingleThread,
            Ownership::Shared,
            Mutability::InteriorBorrow,
        ),
        (
            "৩. Multi-thread Read-only Config",
            Concurrency::MultiThread,
            Ownership::Shared,
            Mutability::Immutable,
        ),
        (
            "৪. Multi-thread Feature Flag Store",
            Concurrency::MultiThread,
            Ownership::Shared,
            Mutability::ReadHeavy,
        ),
        (
            "৫. Multi-thread Shared Counter/Queue",
            Concurrency::MultiThread,
            Ownership::Shared,
            Mutability::InteriorBorrow,
        ),
    ];

    for (title, c, o, m) in scenarios {
        println!("{} => {}", title, recommend_smart_pointer(c, o, m));
    }

    // সবগুলোর অস্তিত্ব ও মৌলিক ব্যবহার প্রদর্শন
    let _b = Box::new(1);
    let _rc = Rc::new(2);
    let _cell = Cell::new(3);
    let _refcell = RefCell::new(4);
    let _arc_mutex = Arc::new(Mutex::new(5));
    let _arc_rwlock = Arc::new(RwLock::new(6));
    let _cow: Cow<'_, str> = Cow::Borrowed("zero-alloc");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_recommendations_accuracy() {
        assert!(recommend_smart_pointer(
            Concurrency::SingleThread,
            Ownership::Shared,
            Mutability::Immutable
        )
        .contains("Rc<T>"));

        assert!(recommend_smart_pointer(
            Concurrency::MultiThread,
            Ownership::Shared,
            Mutability::ReadHeavy
        )
        .contains("Arc<RwLock<T>>"));

        assert!(recommend_smart_pointer(
            Concurrency::SingleThread,
            Ownership::Unique,
            Mutability::InteriorCopy
        )
        .contains("Cell<T>"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. কোড রিভিউ-তে লাল পতাকা (Red Flag): Single-thread CLI টুলে `Arc<Mutex<T>>` ব্যবহার করা, অথবা
//    ownership restructure করে `&mut T` দিয়ে কাজ সারা গেলে অযথা `RefCell` ব্যবহার করা।
// ২. `Rc` ও `RefCell`-এর বদলে অনেক সময় Index-based Arena (`Vec<T>`) ব্যবহার করলে Borrow Checker ও
//    Lifecycle উভয়ই অনেক সহজ ও Cache-friendly হয়।
// ৩. ইন্টারভিউতে সবসময় আগে plain ownership / borrowing (`&T`, `&mut T`) দিয়ে চেষ্টা করার কথা বলবেন,
//    তারপর প্রয়োজনে Smart Pointer-এ যাবেন।
