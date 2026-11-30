//! # 015: MPSC Channel (Multi-Producer, Single-Consumer - `std::sync::mpsc::channel`)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! Log aggregation, telemetry collection, এবং Fan-In architecture-এ ১০০টি worker thread থেকে
//! আসা ডেটা একটি centralized writer/coordinator thread-এ জড়ো করতে হয় (যেমন disk logger বা
//! metrics batch uploader যাতে file lock contention না হয়)। `mpsc::channel` ঠিক এই
//! Multi-Producer, Single-Consumer প্যাটার্নের জন্য তৈরি।
//!
//! ## Core Concepts:
//! - **Unbounded Channel (`mpsc::channel`)**: Sender কখনো block হয় না; buffer heap-এ বাড়তে থাকে।
//! - **`tx.clone()`**: একাধিক producer তৈরি করতে `Sender` clone করা যায়, কিন্তু `Receiver` clone করা যায় না (`!Clone`)।
//! - **`try_recv()` & `recv_timeout()`**: Non-blocking polling এবং bounded waiting-এর জন্য।

use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

#[derive(Debug)]
struct WorkerReport {
    worker_id: usize,
    items_processed: usize,
}

/// Fan-In প্যাটার্ন: অনেকগুলো worker থেকে একটি aggregator-এ রিপোর্ট সংগ্রহ করে।
fn fan_in_collect(num_workers: usize) -> Vec<WorkerReport> {
    let (tx, rx) = mpsc::channel::<WorkerReport>();
    let mut handles = Vec::with_capacity(num_workers);

    for id in 0..num_workers {
        // প্রতিটি worker-এর জন্য Sender-এর একটি clone তৈরি করা হচ্ছে
        let tx_worker = tx.clone();
        handles.push(thread::spawn(move || {
            for batch in 1..=2 {
                let report = WorkerReport {
                    worker_id: id,
                    items_processed: batch * 10,
                };
                tx_worker.send(report).unwrap();
            }
        }));
    }

    // অত্যন্ত গুরুত্বপূর্ণ! মূল `tx` drop না করলে `rx.iter()` চিরতরে অপেক্ষা করবে!
    drop(tx);

    // সব worker তাদের `tx_worker` drop করলে `rx` স্বয়ংক্রিয়ভাবে বন্ধ হবে
    let reports: Vec<WorkerReport> = rx.iter().collect();

    for h in handles {
        h.join().unwrap();
    }
    reports
}

/// `recv_timeout` ব্যবহার করে periodic flush / heartbeat প্যাটার্ন।
fn collect_with_timeout(rx: &mpsc::Receiver<i32>, timeout: Duration) -> Vec<i32> {
    let mut collected = Vec::new();
    loop {
        match rx.recv_timeout(timeout) {
            Ok(val) => collected.push(val),
            Err(RecvTimeoutError::Timeout) => {
                // Timeout হলে আমরা batch flush বা health check করতে পারি, এখানে break করছি
                break;
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    collected
}

fn main() {
    let reports = fan_in_collect(3);
    println!("Total reports collected from 3 workers: {}", reports.len());
    for r in &reports {
        println!("  -> {:?}", r);
    }

    let (tx, rx) = mpsc::channel();
    tx.send(10).unwrap();
    tx.send(20).unwrap();
    // কোনো sender বাকি না রাখলেও timeout চেক করার জন্য এখানে tx রেখে দিচ্ছি
    let batch = collect_with_timeout(&rx, Duration::from_millis(20));
    println!("Collected before timeout: {:?}", batch);
    drop(tx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fan_in_receives_all_messages() {
        let reports = fan_in_collect(4);
        // 4 workers * 2 batches each = 8 reports
        assert_eq!(reports.len(), 8);
        let total_items: usize = reports.iter().map(|r| r.items_processed).sum();
        // প্রতি worker 10 + 20 = 30 items পাঠায় -> 4 * 30 = 120
        assert_eq!(total_items, 120);
    }

    #[test]
    fn test_recv_timeout_returns_partial_batch() {
        let (tx, rx) = mpsc::channel();
        tx.send(1).unwrap();
        tx.send(2).unwrap();
        let res = collect_with_timeout(&rx, Duration::from_millis(10));
        assert_eq!(res, vec![1, 2]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. OOM Risk (Unbounded Channel): `mpsc::channel()`-এর কোনো capacity limit নেই! যদি producer
//    consumer-এর চেয়ে দ্রুত ডেটা পাঠায়, তবে queue মেমরি ফুলে গিয়ে OOM Killer process মেরে ফেলবে।
//    Production-এ **Backpressure**-এর জন্য সবসময় bounded `sync_channel` (বা `crossbeam-channel`) ব্যবহার করুন।
// 2. Single Consumer Limit: আপনার যদি Multiple Consumers (MPMC, যেমন job queue) লাগে, তবে
//    `std::sync::mpsc` যথেষ্ট নয়; `Arc<Mutex<mpsc::Receiver<T>>>` অথবা `crossbeam::channel` ব্যবহার করতে হয়।
