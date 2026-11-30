//! # 009: Mutex Guard Management (`MutexGuard` Lifecycle, Scope Minimization ও Deadlock Prevention)
//!
//! Rust-এ `Mutex::lock()` একটি `LockResult<MutexGuard<'_, T>>` রিটার্ন করে।
//! এই `MutexGuard` যতক্ষণ বেঁচে থাকে, ততক্ষণ লক ধরা থাকে—এবং গার্ড ড্রপ হলেই লক মুক্তি পায়।
//! Production সিস্টেমে **লক কতক্ষণ ধরে রাখা হচ্ছে (Critical Section Size)** তা সরাসরি throughput নির্ধারণ করে!
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - লক ধরে রেখে Network I/O, `sleep`, বা ভারী CPU ক্যালকুলেশন করলে পুরো সিস্টেম সিরিয়াল (ধীর) হয়ে যায়।
//! - `if let` বা `match` expression-এ temporary `MutexGuard` অপ্রত্যাশিতভাবে পুরো ব্লক জুড়ে বেঁচে থাকার ফাঁদ!

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Debug)]
struct JobQueue {
    items: Vec<String>,
}

/// খারাপ প্যাটার্ন বনাম ভালো প্যাটার্ন: লক কেবল ডেটা বের করা বা ঢোকানোর ন্যূনতম সময়ের জন্য নেওয়া।
fn process_next_job_cleanly(queue: &Mutex<JobQueue>) -> Option<String> {
    // ১. ছোট স্কোপে কেবল ডেটা pop করেই সাথে সাথে লক ছেড়ে দেওয়া হয়!
    let maybe_job = {
        let mut guard = queue.lock().unwrap();
        guard.items.pop()
    }; // <-- MutexGuard এখানেই drop হয় (Unlock!)

    // ২. ভারী কাজ (যেমন I/O বা প্রসেসিং) লকের বাইরে করা হচ্ছে যাতে অন্য thread কাজ করতে পারে
    if let Some(job) = maybe_job {
        thread::sleep(Duration::from_millis(2));
        Some(format!("DONE:{}", job))
    } else {
        None
    }
}

/// সাবধানতা: `match` / `if let` স্টেটমেন্টে Temporary Lifetime Extension ফাঁদ!
fn safe_snapshot_length(queue: &Mutex<JobQueue>) -> usize {
    // এখানে semicolon-এর আগেই temporary MutexGuard drop হয়ে যায়, কারণ `len()` একটি `usize` (Copy) রিটার্ন করে
    queue.lock().unwrap().items.len()
}

fn main() {
    let queue = Arc::new(Mutex::new(JobQueue {
        items: (1..=6).map(|i| format!("task_{}", i)).collect(),
    }));

    println!("প্রাথমিক কিউ সাইজ: {}", safe_snapshot_length(&queue));

    let mut handles = Vec::new();
    for worker_id in 0..3 {
        let q = Arc::clone(&queue);
        handles.push(thread::spawn(move || {
            let mut done = Vec::new();
            while let Some(res) = process_next_job_cleanly(&q) {
                done.push(format!("W{}:{}", worker_id, res));
            }
            done
        }));
    }

    let mut total_processed = 0;
    for h in handles {
        let res = h.join().unwrap();
        println!("Worker ফলাফল: {:?}", res);
        total_processed += res.len();
    }
    println!("মোট প্রসেসড জব: {}", total_processed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_jobs_processed_without_deadlock() {
        let queue = Arc::new(Mutex::new(JobQueue {
            items: vec!["a".into(), "b".into(), "c".into(), "d".into()],
        }));

        let q1 = Arc::clone(&queue);
        let q2 = Arc::clone(&queue);
        let t1 = thread::spawn(move || {
            let mut c = 0;
            while process_next_job_cleanly(&q1).is_some() {
                c += 1;
            }
            c
        });
        let t2 = thread::spawn(move || {
            let mut c = 0;
            while process_next_job_cleanly(&q2).is_some() {
                c += 1;
            }
            c
        });

        assert_eq!(t1.join().unwrap() + t2.join().unwrap(), 4);
        assert_eq!(safe_snapshot_length(&queue), 0);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. বিখ্যাত Rust "If-let Temporary Lifetime Trap":
//    `if let Some(item) = mutex.lock().unwrap().pop() { /* এখানে mutex লক এখনো ধরা আছে! */ }`
//    কারণ `if let` এক্সপ্রেশনের পুরো `{ ... }` ব্লক শেষ না হওয়া পর্যন্ত temporary `MutexGuard` drop হয় না!
//    যদি ওই ব্লকের ভেতরে আবার `mutex.lock()` করেন, তবে নিশ্চিত **Deadlock** হবে!
//    সমাধান: আগে `let item = mutex.lock().unwrap().pop();` লিখে সেমিকোলন দিন, তারপর `if let Some(item) = item { ... }`।
// ২. একইভাবে `match` স্টেটমেন্টেও scrutinee-এর temporaries পুরো `match` ব্লক জুড়ে বেঁচে থাকে।
