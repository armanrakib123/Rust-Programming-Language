//! # 008: Acquire and Release Memory Ordering
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - CPU এবং Compiler পারফরম্যান্স বাড়াতে instruction reorder করতে পারে। `Acquire`/`Release`
//!   ordering দিয়ে আমরা সেই reordering নিয়ন্ত্রণ করি যাতে অন্য thread half-initialized data না দেখে।
//!
//! ## Core Concepts:
//! - **`Release` (Store-এ)**: এর আগের কোনো read/write instruction এই store-এর পরে reorder হতে পারবে না।
//! - **`Acquire` (Load-এ)**: এর পরের কোনো read/write instruction এই load-এর আগে reorder হতে পারবে না।
//! - একসাথে ব্যবহার করলে এরা একটি **Happens-Before** সম্পর্ক তৈরি করে (যেমন `Mutex::unlock` = Release, `Mutex::lock` = Acquire)।

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

fn main() {
    let payload = Arc::new(AtomicUsize::new(0));
    let ready = Arc::new(AtomicBool::new(false));

    let p_prod = Arc::clone(&payload);
    let r_prod = Arc::clone(&ready);

    let producer = thread::spawn(move || {
        // ১. আগে ডেটা লিখি (Relaxed যথেষ্ট কারণ Release barrier এটিকে আটকে রাখবে)
        p_prod.store(999, Ordering::Relaxed);
        // ২. Release store নিশ্চিত করে যে উপরের write আগে দৃশ্যমান হবে
        r_prod.store(true, Ordering::Release);
    });

    let p_cons = Arc::clone(&payload);
    let r_cons = Arc::clone(&ready);

    let consumer = thread::spawn(move || {
        // Acquire load যতক্ষণ না true পাচ্ছে ততক্ষণ অপেক্ষা
        while !r_cons.load(Ordering::Acquire) {
            std::hint::spin_loop();
        }
        // Release-Acquire synchronization-এর কারণে এখানে অবশ্যই 999 পাওয়া যাবে!
        p_cons.load(Ordering::Relaxed)
    });

    producer.join().unwrap();
    let observed = consumer.join().unwrap();
    println!("Consumer safely observed payload: {}", observed);
    assert_eq!(observed, 999);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_release_acquire_happens_before() {
        for _ in 0..100 {
            let data = Arc::new(AtomicUsize::new(0));
            let flag = Arc::new(AtomicBool::new(false));
            let (d1, f1) = (Arc::clone(&data), Arc::clone(&flag));
            let t = thread::spawn(move || {
                d1.store(42, Ordering::Relaxed);
                f1.store(true, Ordering::Release);
            });
            while !flag.load(Ordering::Acquire) {
                std::hint::spin_loop();
            }
            assert_eq!(data.load(Ordering::Relaxed), 42);
            t.join().unwrap();
        }
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. x86_64 CPU তুলনামূলক strong memory model (TSO) ব্যবহার করে, তাই ভুল `Relaxed` কোড x86-এ
//    কাজ করলেও ARM64 (Apple Silicon, AWS Graviton, Android)-এ ভেঙে যাবে! তাই সঠিক `Acquire`/`Release` জরুরি।
// 2. `std::hint::spin_loop()` CPU-কে PAUSE/YIELD instruction দেয় যাতে spin-wait-এ পাওয়ার ও pipeline নষ্ট না হয়।
