//! # 013: Tokio MPSC Channel (`tokio::sync::mpsc`)
//!
//! ## Cargo.toml Dependency:
//! ```toml
//! [dependencies]
//! tokio = { version = "1", features = ["full"] }
//! ```
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Bounded `mpsc::channel(capacity)` ব্যবহার করে backpressure-সহ async producer-consumer
//!   pipeline তৈরি করা হয়।

use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel::<String>(4); // Bounded capacity = 4

    for worker_id in 1..=3 {
        let tx_clone = tx.clone();
        tokio::spawn(async move {
            for msg_id in 1..=2 {
                let payload = format!("worker-{}-msg-{}", worker_id, msg_id);
                if tx_clone.send(payload).await.is_err() {
                    break;
                }
            }
        });
    }
    // মূল `tx` drop না করলে `rx.recv().await` কখনো `None` ফিরবে না!
    drop(tx);

    while let Some(msg) = rx.recv().await {
        println!("Consumer processed: {}", msg);
    }
    println!("All producers finished and channel closed cleanly.");
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. সবচেয়ে সাধারণ Tokio বাগ: `tx` ক্লোন করে spawn করার পর মূল `tx` drop করতে ভুলে যাওয়া —
//    ফলে `while let Some(m) = rx.recv().await` চিরকাল ঝুলে থাকে (hang)!
