//! # 014: Channels & Message Passing (`std::sync::mpsc`)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! "Do not communicate by sharing memory; instead, share memory by communicating." — Go/CSP দর্শন,
//! যা Rust-এ **Ownership transfer**-এর মাধ্যমে আরও শক্তিশালী! যখন একটি thread Channel দিয়ে একটি
//! `String` বা `Vec` পাঠায়, তখন সেটির Ownership-ও receiver-এর কাছে চলে যায়। ফলে sender আর ভুল করেও
//! পাঠানো ডেটা modify করতে পারবে না — এটি Compile-time-এ guaranteed!
//!
//! ## Core Concepts:
//! - **Actor / Pipeline Pattern**: প্রতিটি thread নিজস্ব state-এর মালিক এবং শুধু messages আদান-প্রদান করে।
//! - **Disconnect Detection**: সব `Sender` drop হলে `Receiver::recv()` স্বয়ংক্রিয়ভাবে `Err(RecvError)` দেয়,
//!   এবং `Receiver` drop হলে `Sender::send()` `Err(SendError(msg))` রিটার্ন করে (graceful shutdown)।
//! - **Ownership Transfer**: `send(val)` value-কে move করে নেয়, কোনো lock ছাড়াই zero-copy handoff!

use std::sync::mpsc;
use std::thread;

#[derive(Debug, PartialEq)]
enum LogEvent {
    Info(String),
    Warning { code: u16, msg: String },
    Shutdown,
}

/// একটি multi-stage pipeline: Producer -> Transformer -> Aggregator
fn run_message_pipeline(inputs: Vec<&'static str>) -> Vec<String> {
    let (tx_raw, rx_raw) = mpsc::channel::<LogEvent>();
    let (tx_out, rx_out) = mpsc::channel::<String>();

    // Stage 1: Producer thread
    let producer = thread::spawn(move || {
        for (i, text) in inputs.into_iter().enumerate() {
            let event = if i % 2 == 0 {
                LogEvent::Info(text.to_string())
            } else {
                LogEvent::Warning {
                    code: 429,
                    msg: text.to_string(),
                }
            };
            // `event`-এর ownership channel-এ move হয়ে গেল
            tx_raw.send(event).expect("Transformer disconnected");
        }
        tx_raw.send(LogEvent::Shutdown).unwrap();
    });

    // Stage 2: Transformer thread
    let transformer = thread::spawn(move || {
        // `rx_raw.iter()` বা `while let Ok(ev) = rx_raw.recv()` চ্যানেল বন্ধ না হওয়া পর্যন্ত চলে
        while let Ok(event) = rx_raw.recv() {
            match event {
                LogEvent::Info(s) => {
                    tx_out.send(format!("[INFO] {}", s.to_uppercase())).unwrap();
                }
                LogEvent::Warning { code, msg } => {
                    tx_out
                        .send(format!("[WARN:{}] {}", code, msg.to_uppercase()))
                        .unwrap();
                }
                LogEvent::Shutdown => break,
            }
        }
        // `tx_out` এখানে drop হলে Stage 3 বুঝবে আর কোনো মেসেজ আসবে না
    });

    // Stage 3: Aggregator (main thread-এ)
    let results: Vec<String> = rx_out.iter().collect();

    producer.join().unwrap();
    transformer.join().unwrap();
    results
}

fn main() {
    let logs = vec!["server started", "rate limit near", "cache warmed"];
    let formatted = run_message_pipeline(logs);
    for line in &formatted {
        println!("{}", line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pipeline_transforms_and_shuts_down() {
        let out = run_message_pipeline(vec!["boot", "slow query"]);
        assert_eq!(
            out,
            vec!["[INFO] BOOT", "[WARN:429] SLOW QUERY"]
        );
    }

    #[test]
    fn test_send_returns_error_when_receiver_dropped() {
        let (tx, rx) = mpsc::channel::<i32>();
        drop(rx);
        let err = tx.send(42).unwrap_err();
        // SendError মূল value-টি ফেরত দেয় যাতে caller চাইলে retry/fallback করতে পারে!
        assert_eq!(err.0, 42);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Deadlock via Unclosed Sender: আপনি যদি একটি `tx` clone main thread-এ রেখে দেন এবং
//    `for msg in rx` loop চালান, তবে worker threads শেষ হলেও `rx` কখনো EOF পাবে না — main thread
//    চিরতরে hang হয়ে থাকবে! সমাধান: অপ্রয়োজনীয় `tx` explicit `drop(tx)` করুন।
// 2. Ownership Advantage: Go বা Java-তে channel দিয়ে pointer পাঠানোর পরও sender সেটি mutate করতে পারে,
//    ফলে subtle data race হয়। Rust-এ `send(data)` ownership move করে দেয়, তাই compile-time safety মেলে।
