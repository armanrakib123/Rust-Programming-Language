//! # 013: Memory Ordering (`std::sync::atomic::Ordering`)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! Modern compilers এবং CPUs (বিশেষ করে ARM64/Apple Silicon বা POWER) performance বাড়াতে
//! memory reads ও writes **reorder** করে! সিঙ্গেল-থ্রেড প্রোগ্রামে এর প্রভাব না পড়লেও,
//! lock-free multi-threaded কোডে ভুল `Ordering` ব্যবহার করলে অন্য thread অসম্পূর্ণ বা
//! uninitialized state দেখতে পায় (যা কেবল production load-এ মাঝে মাঝে ঘটে — Heisenbug!)।
//!
//! ## Core Concepts (Weakest to Strongest):
//! 1. **`Relaxed`**: শুধু atomicity নিশ্চিত করে, কোনো memory reordering বাধা দেয় না (metrics/counters-এর জন্য)।
//! 2. **`Release` (Store)**: এর আগের কোনো read/write এর পরে reorder হতে পারবে না (data publish করা)।
//! 3. **`Acquire` (Load)**: এর পরের কোনো read/write এর আগে reorder হতে পারবে না (published data দেখা)।
//!    **Release-Acquire Pair** মিলে *Happens-Before* সম্পর্ক তৈরি করে!
//! 4. **`AcqRel`**: Read-Modify-Write (`fetch_add`, `compare_exchange`) অপারেশনে একসাথে Acquire + Release।
//! 5. **`SeqCst` (Sequentially Consistent)**: সব thread-এর জন্য একটি single global total order;
//!    সবচেয়ে নিরাপদ এবং default choice যখন নিশ্চিত না হন, তবে ARM-এ কিছুটা ব্যয়বহুল।

use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

/// Release-Acquire দিয়ে তৈরি একটি সরল Spinlock / One-shot Publisher।
/// এখানে `ready.store(true, Release)` এবং `ready.load(Acquire)` কীভাবে data visibility
/// নিশ্চিত করে তা দেখানো হয়েছে।
struct OneShotSlot<T> {
    data: UnsafeCell<Option<T>>,
    ready: AtomicBool,
}

// `T: Send` হলে আমরা নিরাপদে OneShotSlot-কে thread-এর মধ্যে share করতে পারি কারণ
// atomic `ready` flag দিয়ে exclusive access নিয়ন্ত্রণ করা হচ্ছে।
unsafe impl<T: Send> Sync for OneShotSlot<T> {}

impl<T> OneShotSlot<T> {
    fn new() -> Self {
        Self {
            data: UnsafeCell::new(None),
            ready: AtomicBool::new(false),
        }
    }

    /// Producer: আগে data লেখে, তারপর `Release` ordering দিয়ে flag true করে।
    fn publish(&self, value: T) {
        // SAFETY: `ready` এখনো false, তাই কোনো reader এখনো `data` পড়ছে না।
        unsafe {
            *self.data.get() = Some(value);
        }
        // `Release` নিশ্চিত করে যে উপরের `*self.data.get() = Some(value)` write-টি
        // কোনোভাবেই `ready = true` হওয়ার পরে reorder হবে না!
        self.ready.store(true, Ordering::Release);
    }

    /// Consumer: `Acquire` ordering দিয়ে flag দেখে, true হলে নিশ্চিতভাবে data দেখতে পায়।
    fn try_consume(&self) -> Option<&T> {
        // `Acquire` নিশ্চিত করে যে নিচের `data` read-টি `ready.load` এর আগে ঘটবে না!
        if self.ready.load(Ordering::Acquire) {
            // SAFETY: Producer-এর `Release` এবং আমাদের `Acquire` synchronize-with সম্পর্ক
            // তৈরি করেছে, তাই write-টি এখন ১০০% দৃশ্যমান।
            unsafe { (*self.data.get()).as_ref() }
        } else {
            None
        }
    }
}

/// `SeqCst`-এর প্রয়োজনীয়তা (Dekker's / Store-Buffering pattern):
/// যখন দুটি আলাদা atomic variable-এর মধ্যে total global order দরকার হয়।
fn demonstrate_seqcst_total_order() -> (usize, usize) {
    let x = Arc::new(AtomicUsize::new(0));
    let y = Arc::new(AtomicUsize::new(0));
    let r1 = Arc::new(AtomicUsize::new(0));
    let r2 = Arc::new(AtomicUsize::new(0));

    let (x1, y1, r1_c) = (Arc::clone(&x), Arc::clone(&y), Arc::clone(&r1));
    let t1 = thread::spawn(move || {
        x1.store(1, Ordering::SeqCst);
        r1_c.store(y1.load(Ordering::SeqCst), Ordering::SeqCst);
    });

    let (x2, y2, r2_c) = (Arc::clone(&x), Arc::clone(&y), Arc::clone(&r2));
    let t2 = thread::spawn(move || {
        y2.store(1, Ordering::SeqCst);
        r2_c.store(x2.load(Ordering::SeqCst), Ordering::SeqCst);
    });

    t1.join().unwrap();
    t2.join().unwrap();

    // `SeqCst`-এ (0, 0) কখনোই সম্ভব নয়! (Relaxed হলে CPU store buffer-এর কারণে 0,0 সম্ভব হতো!)
    (r1.load(Ordering::SeqCst), r2.load(Ordering::SeqCst))
}

fn main() {
    let slot = Arc::new(OneShotSlot::new());
    let slot_prod = Arc::clone(&slot);

    let producer = thread::spawn(move || {
        slot_prod.publish(String::from("Config v2.0 Published via Release-Acquire!"));
    });

    let slot_cons = Arc::clone(&slot);
    let consumer = thread::spawn(move || loop {
        if let Some(msg) = slot_cons.try_consume() {
            println!("Consumer observed: {}", msg);
            break;
        }
        std::hint::spin_loop();
    });

    producer.join().unwrap();
    consumer.join().unwrap();

    let pair = demonstrate_seqcst_total_order();
    println!("SeqCst observation pair (never (0,0)): {:?}", pair);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_release_acquire_visibility() {
        let slot = Arc::new(OneShotSlot::new());
        let s1 = Arc::clone(&slot);
        let p = thread::spawn(move || s1.publish(vec![10, 20, 30]));
        p.join().unwrap();
        assert_eq!(slot.try_consume(), Some(&vec![10, 20, 30]));
    }

    #[test]
    fn test_seqcst_never_sees_both_zeros() {
        for _ in 0..50 {
            let (a, b) = demonstrate_seqcst_total_order();
            assert!(a == 1 || b == 1);
        }
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Golden Rule: যদি memory ordering নিয়ে ১০০% নিশ্চিত না হন, সবসময় `Ordering::SeqCst` দিয়ে শুরু করুন।
//    Profiling-এ প্রমাণ না হওয়া পর্যন্ত `Relaxed` বা `Release/Acquire` micro-optimize করতে যাবেন না।
// 2. x86 vs ARM Trap: x86-64 hardware-এ TSO (Total Store Order) থাকায় অনেক ভুল `Relaxed` কোড আপনার
//    laptop-এ কাজ করে যাবে, কিন্তু AWS Graviton (ARM64) বা Apple Silicon-এ production-এ crash করবে!
// 3. `Consume` ordering: C++20/Rust-এ এটি discouraged/unimplemented; এর বদলে `Acquire` ব্যবহার করুন।
