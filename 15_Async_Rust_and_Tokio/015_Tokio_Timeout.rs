//! # 015: Tokio Timeout (`tokio::time::timeout`)
//!
//! ## Cargo.toml Dependency:
//! ```toml
//! [dependencies]
//! tokio = { version = "1", features = ["full"] }
//! ```
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Microservices-এ "Never make a network call without a timeout!" — নাহলে একটি ধীর upstream
//!   পুরো সার্ভারের connection pool ও memory নিঃশেষ করে দেয় (Cascading Failure)।

use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn slow_downstream_rpc() -> &'static str {
    sleep(Duration::from_millis(200)).await;
    "RPC Response"
}

#[tokio::main]
async fn main() {
    // 50ms timeout দিয়ে 200ms-এর RPC কল করি
    match timeout(Duration::from_millis(50), slow_downstream_rpc()).await {
        Ok(res) => println!("Success: {}", res),
        Err(_elapsed) => {
            // Timeout হলে ভেতরের Future-টি স্বয়ংক্রিয়ভাবে Drop হয়ে Cancel হয়!
            println!("Timeout! Upstream RPC exceeded 50ms budget.");
        }
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Rust Async Cancellation: `timeout` মেয়াদ শেষ হলে future-টি শুধু drop করে — তাই future-এর
//    ভেতরে থাকা RAII guard বা socket স্বয়ংক্রিয়ভাবে close হয়।
