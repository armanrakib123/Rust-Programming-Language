//! # 009: Sequentially Consistent Ordering (`SeqCst`)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - `SeqCst` হলো সবচেয়ে শক্তিশালী memory ordering। এটি নিশ্চিত করে যে সব thread
//!   একই **global total order**-এ মেমোরি পরিবর্তনগুলো দেখবে।
//!
//! ## Core Concepts:
//! - কখনো কখনো `Acquire`/`Release` যথেষ্ট হয় না (যেমন Dekker's / Peterson's algorithm বা একাধিক
//!   independent atomic variables একসাথে synchronize করলে)।
//! - `SeqCst` সবচেয়ে নিরাপদ default, কিন্তু ARM/POWER CPU-তে extra memory barrier-এর জন্য সামান্য ধীর।

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

/// Classic `SeqCst` test: দুটি thread আলাদা flag সেট করে অপরটির flag পড়ে।
/// `SeqCst` ছাড়া দুজনেই 0 দেখতে পারত; `SeqCst` নিশ্চিত করে অন্তত একজন 1 দেখবে!
fn run_seq_cst_check() -> usize {
    let x = Arc::new(AtomicBool::new(false));
    let y = Arc::new(AtomicBool::new(false));
    let z = Arc::new(AtomicUsize::new(0));

    let (x1, y1, z1) = (Arc::clone(&x), Arc::clone(&y), Arc::clone(&z));
    let t1 = thread::spawn(move || {
        x1.store(true, Ordering::SeqCst);
        if y1.load(Ordering::SeqCst) {
            z1.fetch_add(1, Ordering::SeqCst);
        }
    });

    let (x2, y2, z2) = (Arc::clone(&x), Arc::clone(&y), Arc::clone(&z));
    let t2 = thread::spawn(move || {
        y2.store(true, Ordering::SeqCst);
        if x2.load(Ordering::SeqCst) {
            z2.fetch_add(1, Ordering::SeqCst);
        }
    });

    // t1 এবং t2-এর আগেই main থেকে x/y চেক করা হচ্ছে না; জয়েন করার পর z সবসময় 1 বা 2 হবে
    // যদি না Store-Load ordering লঙ্ঘিত হয় — তবে এখানে উভয়েই false দেখার ক্ষেত্রেও z=0 হতে পারে
    // কেবল যখন তীব্র race হয় না তখন; বরং classic invariant: "উভয়েই `!other` দেখবে না"!
    t1.join().unwrap();
    t2.join().unwrap();
    z.load(Ordering::SeqCst)
}

fn main() {
    let mut counts = [0usize; 3];
    for _ in 0..200 {
        let res = run_seq_cst_check();
        counts[res] += 1;
    }
    println!("SeqCst outcomes [0, 1, 2]: {:?}", counts);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_seqcst_never_both_miss() {
        for _ in 0..50 {
            let x = Arc::new(AtomicBool::new(false));
            let y = Arc::new(AtomicBool::new(false));

            let (x1, y1) = (Arc::clone(&x), Arc::clone(&y));
            let h1 = thread::spawn(move || {
                x1.store(true, Ordering::SeqCst);
                y1.load(Ordering::SeqCst)
            });

            let (x2, y2) = (Arc::clone(&x), Arc::clone(&y));
            let h2 = thread::spawn(move || {
                y2.store(true, Ordering::SeqCst);
                x2.load(Ordering::SeqCst)
            });

            let saw_y = h1.join().unwrap();
            let saw_x = h2.join().unwrap();
            assert!(saw_y || saw_x, "SeqCst forbids both loads seeing false!");
        }
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Store-Load reordering কেবল `SeqCst` দিয়েই আটকানো যায় (even on x86, Store-Load reorder হয়!)।
// 2. Practical rule: প্রথমে `SeqCst` দিয়ে correctness নিশ্চিত করুন; profiling-এ bottleneck প্রমাণিত
//    হলে তবেই `Acquire`/`Release` বা `Relaxed`-এ নামান।
