//! # 011: Arc<T> Basics (Atomically Reference Counted Shared Ownership)
//!
//! `Arc<T>` হলো `Rc<T>`-এর Thread-Safe সংস্করণ। এখানে রেফারেন্স কাউন্ট বাড়ানো ও কমানো হয়
//! CPU-এর Atomic instructions (`fetch_add`, `fetch_sub`) ব্যবহার করে, তাই একাধিক thread
//! একসাথে নিরাপদে `Arc<T>` clone ও drop করতে পারে।
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - Multi-threaded ও Async (Tokio) সার্ভারে Read-only config, ML model weights, বা Lookup table share করা।
//! - `Rc` বনাম `Arc` পারফরম্যান্স trade-off (Atomic cache-line bouncing) বোঝা।
//!
//! ## Complexity & Thread Safety:
//! - `Arc::clone(&arc)`: O(1) — কিন্তু `AtomicUsize::fetch_add` ব্যবহার করায় CPU cache line synchronization ঘটে।
//! - `Arc<T>` তখনই `Send + Sync` হয় যখন `T: Send + Sync` হয়!

use std::sync::Arc;
use std::thread;

#[derive(Debug)]
struct RoutingTable {
    version: u32,
    endpoints: Vec<String>,
}

/// একাধিক worker thread-এ একই `RoutingTable` zero-copy-তে শেয়ার করে রিড করে।
fn query_from_threads(table: Arc<RoutingTable>, worker_count: usize) -> Vec<String> {
    let mut handles = Vec::with_capacity(worker_count);

    for id in 0..worker_count {
        // প্রতিটি thread-এর জন্য নতুন Arc handle তৈরি (শুধু atomic counter বাড়ে, Vec কপি হয় না!)
        let shared = Arc::clone(&table);
        handles.push(thread::spawn(move || {
            let idx = id % shared.endpoints.len();
            format!(
                "Worker-{}: v{} -> {}",
                id, shared.version, shared.endpoints[idx]
            )
        }));
    }

    handles
        .into_iter()
        .map(|h| h.join().expect("Worker thread panicked"))
        .collect()
}

fn main() {
    let table = Arc::new(RoutingTable {
        version: 42,
        endpoints: vec![
            "10.0.1.10:8080".to_string(),
            "10.0.1.11:8080".to_string(),
            "10.0.1.12:8080".to_string(),
        ],
    });

    println!("প্রাথমিক strong_count: {}", Arc::strong_count(&table));
    let results = query_from_threads(Arc::clone(&table), 4);
    for line in results {
        println!("{}", line);
    }

    // সব worker thread join হয়ে গেছে, তাই count আবার 1
    println!("সব thread শেষ হওয়ার পর strong_count: {}", Arc::strong_count(&table));

    // Arc<[T]> বা Arc<str> ব্যবহার করে এক-ধাপে কম allocation (single fat-pointer indirection)
    let shared_slice: Arc<[i32]> = Arc::from([10, 20, 30, 40]);
    println!("Arc<[i32]> slice: {:?}", &*shared_slice);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_arc_shared_across_threads() {
        let table = Arc::new(RoutingTable {
            version: 7,
            endpoints: vec!["ep-a".into(), "ep-b".into()],
        });

        let results = query_from_threads(Arc::clone(&table), 6);
        assert_eq!(results.len(), 6);
        assert!(results[0].contains("v7 -> ep-a"));
        assert!(results[1].contains("v7 -> ep-b"));
        assert_eq!(Arc::strong_count(&table), 1);
    }

    #[test]
    fn test_arc_str_avoids_double_indirection() {
        let s1: Arc<str> = Arc::from("google-scale-rust");
        let s2 = Arc::clone(&s1);
        assert_eq!(&*s1, "google-scale-rust");
        assert!(Arc::ptr_eq(&s1, &s2));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. কেন `Arc<String>` এর চেয়ে `Arc<str>` ভালো?
//    `Arc<String>`-এ দুবার pointer jump হয় (Arc -> String -> heap buffer)। `Arc<str>` একবারেই UTF-8 bytes রাখে!
// ২. ভুল ধারণা: অনেকেই ভাবেন `Arc<T>` নিলেই ডেটা thread-safe ও mutable হয়। আসলে `Arc<T>` শুধু immutable sharing দেয়;
//    অভ্যন্তরীণ `T` যদি thread-safe না হয় (যেমন `Arc<RefCell<T>>`), তবে Rust কম্পাইলই করতে দেবে না!
// ৩. খুব tight loop-এ `Arc::clone` করলে CPU cores-এর মধ্যে cache-line ping-pong (false sharing) হয়ে throughput কমতে পারে।
