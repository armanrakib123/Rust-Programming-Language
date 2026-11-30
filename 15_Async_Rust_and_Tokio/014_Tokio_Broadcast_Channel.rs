//! # 014: Tokio Broadcast Channel (`tokio::sync::broadcast`)
//!
//! ## Cargo.toml Dependency:
//! ```toml
//! [dependencies]
//! tokio = { version = "1", features = ["full"] }
//! ```
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Real-time Chat Room, Live Stock Ticker, এবং Graceful Shutdown notification-এ একটি
//!   ইভেন্ট সকল subscriber-এর কাছে পৌঁছাতে `broadcast` ব্যবহৃত হয়।

use tokio::sync::broadcast;

#[tokio::main]
async fn main() {
    let (tx, _rx_unused) = broadcast::channel::<String>(16);

    let mut sub1 = tx.subscribe();
    let mut sub2 = tx.subscribe();

    let h1 = tokio::spawn(async move {
        while let Ok(msg) = sub1.recv().await {
            println!("[Subscriber 1] {}", msg);
        }
    });

    let h2 = tokio::spawn(async move {
        while let Ok(msg) = sub2.recv().await {
            println!("[Subscriber 2] {}", msg);
        }
    });

    tx.send("Event: New Order #101".into()).unwrap();
    tx.send("Event: Payment Settled".into()).unwrap();
    drop(tx); // সব sender drop হলে receiver-রা `RecvError::Closed` পেয়ে বের হয়

    let _ = tokio::join!(h1, h2);
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Slow Subscriber Lagging: যদি কোনো subscriber buffer size (16)-এর চেয়ে বেশি পিছিয়ে পড়ে,
//    তবে সে `Err(RecvError::Lagged(n))` পায় এবং পুরনো মেসেজগুলো বাদ পড়ে (OOM ঠেকাতে)!
