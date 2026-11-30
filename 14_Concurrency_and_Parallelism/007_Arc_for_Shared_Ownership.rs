//! # 007: `Arc` for Shared Ownership (`std::sync::Arc`)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! বড় configuration objects, ML model weights, routing tables, বা read-only lookup maps
//! যখন ১০০টি worker thread-এর মধ্যে share করতে হয়, তখন প্রতিটি thread-এর জন্য data `clone()`
//! করা memory ও CPU-এর অপচয়। `Arc<T>` (Atomically Reference Counted) হলো thread-safe
//! shared ownership smart pointer যা heap-এ ডেটা একবার রাখে এবং শুধুমাত্র atomic pointer count
//! বাড়িয়ে/কমিয়ে নিরাপদে memory manage করে।
//!
//! ## Core Concepts:
//! - **`Rc<T>` vs `Arc<T>`**: `Rc<T>` non-atomic reference count ব্যবহার করে (fast, single-thread only)।
//!   `Arc<T>` CPU-এর atomic instructions (`fetch_add`, `fetch_sub`) ব্যবহার করে (thread-safe)।
//! - **Immutability by Default**: `Arc<T>` কেবল `&T` দেয়। ভেতরের ডেটা mutate করতে চাইলে `Mutex`, `RwLock`,
//!   বা `Atomic*` types লাগবে।
//! - **Memory Leak Risk**: `Arc` দিয়ে cyclic reference (`A -> B -> A`) তৈরি করলে strong count কখনো 0 হয় না;
//!   তখন `Weak<T>` (`Arc::downgrade`) ব্যবহার করতে হয়।

use std::sync::{Arc, Weak};
use std::thread;

#[derive(Debug)]
struct RoutingTable {
    version: u32,
    routes: Vec<String>,
}

/// Read-only shared configuration-কে কোনো deep copy ছাড়াই একাধিক thread-এ ব্যবহার করে।
fn distribute_read_only_table(table: Arc<RoutingTable>, worker_count: usize) -> Vec<usize> {
    let mut handles = Vec::with_capacity(worker_count);

    for id in 0..worker_count {
        // `Arc::clone(&table)` ডেটা কপি করে না; শুধু atomic strong_count += 1 করে!
        let table_ref = Arc::clone(&table);
        handles.push(thread::spawn(move || {
            println!(
                "Worker {} reading RoutingTable v{} (strong_count={})",
                id,
                table_ref.version,
                Arc::strong_count(&table_ref)
            );
            table_ref.routes.len()
        }));
    }

    handles.into_iter().map(|h| h.join().unwrap()).collect()
}

/// `Arc::try_unwrap` এবং `Weak` reference-এর lifecycle প্রদর্শন।
fn demonstrate_weak_and_unwrap() {
    let data = Arc::new(String::from("Shared Cache Entry"));
    let weak_ref: Weak<String> = Arc::downgrade(&data);

    // Strong count এখনও 1, weak count 1
    assert!(weak_ref.upgrade().is_some());
    println!("Weak upgrade succeeded: {:?}", weak_ref.upgrade());

    // মূল Arc drop হলে heap memory free হয়ে যাবে, এমনকি Weak থাকলেও!
    drop(data);
    assert!(weak_ref.upgrade().is_none());
    println!("After dropping strong Arc, weak upgrade returns: {:?}", weak_ref.upgrade());
}

fn main() {
    let table = Arc::new(RoutingTable {
        version: 42,
        routes: vec!["/users".into(), "/orders".into(), "/payments".into()],
    });

    let lengths = distribute_read_only_table(Arc::clone(&table), 3);
    println!("Route counts observed by workers: {:?}", lengths);

    // সব worker শেষ হওয়ার পর strong_count আবার 1-এ ফিরে এসেছে
    println!("Strong count after threads joined: {}", Arc::strong_count(&table));

    // যেহেতু strong_count == 1, তাই `Arc::try_unwrap` দিয়ে owned value ফেরত পাওয়া সম্ভব!
    let owned_table = Arc::try_unwrap(table).expect("Still shared elsewhere");
    println!("Unwrapped owned table version: {}", owned_table.version);

    demonstrate_weak_and_unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_arc_shared_count_and_try_unwrap() {
        let table = Arc::new(RoutingTable {
            version: 1,
            routes: vec!["/health".into()],
        });
        let res = distribute_read_only_table(Arc::clone(&table), 4);
        assert_eq!(res, vec![1, 1, 1, 1]);
        assert_eq!(Arc::strong_count(&table), 1);
        assert!(Arc::try_unwrap(table).is_ok());
    }

    #[test]
    fn test_weak_pointer_does_not_keep_alive() {
        let strong = Arc::new(99);
        let weak = Arc::downgrade(&strong);
        assert_eq!(*weak.upgrade().unwrap(), 99);
        drop(strong);
        assert!(weak.upgrade().is_none());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Style Tip: `table.clone()`-এর পরিবর্তে `Arc::clone(&table)` লেখা idiomatic Rust,
//    কারণ এটি স্পষ্ট করে যে এটি একটি সস্তা atomic pointer clone, কোনো ব্যয়বহুল deep clone নয়।
// 2. Pitfall: `Arc<T>` তখনই `Send + Sync` হয় যখন `T: Send + Sync`! যদি `T` হয় `Rc` বা `RefCell`,
//    তবে `Arc<RefCell<T>>` compile হবে না।
// 3. `Arc::make_mut`: Copy-on-Write (CoW) প্যাটার্নে যখন strong_count > 1 থাকে, `make_mut` ডেটা
//    clone করে mutate করার সুবিধা দেয়।
