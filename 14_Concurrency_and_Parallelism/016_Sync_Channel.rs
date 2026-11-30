//! # 016: Bounded `sync_channel` & Backpressure (`std::sync::mpsc::sync_channel`)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! Distributed systems ও data pipelines-এ **Backpressure** হলো সিস্টেমকে overload ও
//! Out-Of-Memory (OOM) crash থেকে বাঁচানোর প্রধান হাতিয়ার। Consumer যখন ধীর হয়ে যায়
//! (যেমন database slow হলে), তখন `sync_channel(bound)` producer-কে block করে দেয় যাতে
//! memory usage একটি নির্দিষ্ট সীমার (bounded capacity) মধ্যে থাকে।
//!
//! ## Core Concepts:
//! - **Bounded Buffer (`bound > 0`)**: চ্যানেলে সর্বোচ্চ `bound` সংখ্যক মেসেজ জমতে পারে। Full হলে `send()` block হয়।
//! - **Rendezvous Channel (`bound == 0`)**: কোনো buffer নেই! Sender এবং Receiver একসাথে
//!   হাতে-হাতে (synchronously) মেসেজ বিনিময় না করা পর্যন্ত দুজনই block থাকে।
//! - **`try_send()`**: Buffer পূর্ণ থাকলে block না হয়ে `Err(TrySendError::Full(val))` দেয় — Load Shedding-এর জন্য আদর্শ!

use std::sync::mpsc::{self, TrySendError};
use std::thread;
use std::time::Duration;

/// Bounded channel দিয়ে Producer-Consumer Backpressure প্রদর্শন।
fn run_bounded_backpressure(capacity: usize, total_items: usize) -> Vec<usize> {
    let (tx, rx) = mpsc::sync_channel::<usize>(capacity);

    let producer = thread::spawn(move || {
        for item in 1..=total_items {
            // Buffer পূর্ণ থাকলে producer এখানেই অপেক্ষা করবে (Backpressure!)
            tx.send(item).unwrap();
        }
    });

    // ধীর consumer simulation
    let consumer = thread::spawn(move || {
        let mut received = Vec::with_capacity(total_items);
        for item in rx {
            thread::sleep(Duration::from_millis(2));
            received.push(item);
        }
        received
    });

    producer.join().unwrap();
    consumer.join().unwrap()
}

/// Load Shedding প্যাটার্ন: Queue পূর্ণ হলে request drop করে fast failure (HTTP 503) রিটার্ন করা।
fn submit_with_load_shedding(tx: &mpsc::SyncSender<String>, job: String) -> Result<(), &'static str> {
    match tx.try_send(job) {
        Ok(()) => Ok(()),
        Err(TrySendError::Full(_dropped_job)) => Err("Queue full: shedding load (503 Service Unavailable)"),
        Err(TrySendError::Disconnected(_)) => Err("Worker pool shut down"),
    }
}

/// Rendezvous Channel (`bound = 0`): Strict synchronous handoff।
fn demonstrate_rendezvous() -> &'static str {
    let (tx, rx) = mpsc::sync_channel(0);
    let h = thread::spawn(move || {
        // Receiver `recv()` কল না করা পর্যন্ত `send()` এখানে আটকে থাকবে
        tx.send("Direct Handoff").unwrap();
    });
    let msg = rx.recv().unwrap();
    h.join().unwrap();
    msg
}

fn main() {
    let items = run_bounded_backpressure(2, 6);
    println!("Processed with bounded capacity=2: {:?}", items);

    let (tx, rx) = mpsc::sync_channel(1);
    println!("Submit 1: {:?}", submit_with_load_shedding(&tx, "Job A".into()));
    println!("Submit 2 (should shed): {:?}", submit_with_load_shedding(&tx, "Job B".into()));
    assert_eq!(rx.recv().unwrap(), "Job A");

    println!("Rendezvous result: {}", demonstrate_rendezvous());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bounded_channel_delivers_in_fifo_order() {
        let res = run_bounded_backpressure(2, 5);
        assert_eq!(res, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_try_send_load_shedding_when_full() {
        let (tx, _rx) = mpsc::sync_channel(2);
        assert!(submit_with_load_shedding(&tx, "j1".into()).is_ok());
        assert!(submit_with_load_shedding(&tx, "j2".into()).is_ok());
        // ৩য় কাজটি buffer (2) পূর্ণ থাকায় reject হবে
        assert!(submit_with_load_shedding(&tx, "j3".into()).is_err());
    }

    #[test]
    fn test_rendezvous_channel() {
        assert_eq!(demonstrate_rendezvous(), "Direct Handoff");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. System Design Gold: ইন্টারভিউতে সবসময় জিজ্ঞেস করা হয় "What happens if downstream is slow?"
//    উত্তর: Bounded queue + Backpressure (`send`) অথবা Load Shedding (`try_send` দিয়ে দ্রুত 503 দেওয়া),
//    নইলে unbounded queue latency ও memory দুটোই ধ্বংস করে (Little's Law)।
// 2. Pitfall: একই thread-এ `sync_channel(0)` বা full `sync_channel(N)`-এ `send()` কল করলে
//    নিজেই নিজেকে চিরতরে block করে deadlock ঘটাবে!
