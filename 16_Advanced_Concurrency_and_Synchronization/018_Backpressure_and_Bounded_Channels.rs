//! # 018: Backpressure and Bounded Channels (ব্যাকপ্রেশার ও বাউন্ডেড চ্যানেল)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - যদি Producer (যেমন HTTP requests) Consumer (যেমন DB writer)-এর চেয়ে দ্রুত মেসেজ পাঠায়
//!   এবং queue unbounded হয়, তবে RAM শেষ হয়ে পুরো সার্ভিস **OOM Crash** করবে!
//! - **Backpressure** মানে consumer ধীর হলে producer-কে ধীর করা বা reject (`429 Too Many Requests`) করা।
//!
//! ## Core Concepts:
//! - `std::sync::mpsc::sync_channel(cap)` একটি fixed-capacity bounded channel দেয়।
//! - `send()` block করে, আর `try_send()` সাথে সাথে `Err(TrySendError::Full(_))` দেয় (Load Shedding-এর জন্য আদর্শ!)।

use std::sync::mpsc::{self, TrySendError};
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::sync_channel::<u32>(2); // সর্বোচ্চ ২টি item বাফারে থাকতে পারবে

    let producer = thread::spawn(move || {
        let mut accepted = 0;
        let mut shedded = 0;
        for req_id in 1..=6 {
            match tx.try_send(req_id) {
                Ok(()) => {
                    println!("[Producer] Accepted request {}", req_id);
                    accepted += 1;
                }
                Err(TrySendError::Full(id)) => {
                    println!("[Producer] Backpressure! Shedded request {}", id);
                    shedded += 1;
                }
                Err(TrySendError::Disconnected(_)) => break,
            }
            thread::sleep(Duration::from_millis(5));
        }
        (accepted, shedded)
    });

    // ধীরগতির consumer
    let consumer = thread::spawn(move || {
        let mut processed = Vec::new();
        while let Ok(item) = rx.recv() {
            thread::sleep(Duration::from_millis(20));
            processed.push(item);
        }
        processed
    });

    let (acc, shed) = producer.join().unwrap();
    let done = consumer.join().unwrap();
    println!("Accepted: {}, Shedded: {}, Processed: {:?}", acc, shed, done);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bounded_channel_try_send_backpressure() {
        let (tx, rx) = mpsc::sync_channel(2);
        assert!(tx.try_send(1).is_ok());
        assert!(tx.try_send(2).is_ok());
        assert!(matches!(tx.try_send(3), Err(TrySendError::Full(3))));
        assert_eq!(rx.recv().unwrap(), 1);
        assert!(tx.try_send(3).is_ok());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Production Rule: কখনোই production সার্ভিসে unbounded queue ব্যবহার করবেন না।
// 2. Load Shedding vs Blocking: Latency-sensitive API-তে `try_send` দিয়ে সাথে সাথে `HTTP 429`
//    বা `503` ফেরত দেওয়া ভালো, যাতে পুরো upstream system cascade failure-এ না পড়ে।
