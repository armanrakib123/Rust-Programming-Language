//! # 012: Async Channels Overview (`oneshot`, `mpsc`, `watch`, `broadcast`)
//!
//! ## Cargo.toml Dependency:
//! ```toml
//! [dependencies]
//! tokio = { version = "1", features = ["full"] }
//! ```
//!
//! ## Tokio-র ৪টি প্রধান Channel-এর সঠিক ব্যবহার:
//! - `oneshot`: ঠিক ১টি মান পাঠানোর জন্য (Request-Response Actor pattern)।
//! - `mpsc`: একাধিক producer -> ১টি consumer (Job queue / Worker pipeline)।
//! - `watch`: সর্বশেষ config/state broadcast (শুধু latest value থাকে)।
//! - `broadcast`: প্রতিটি subscriber প্রতিটি মেসেজের কপি পায় (Pub/Sub, Chat room)।

use tokio::sync::{oneshot, watch};

#[tokio::main]
async fn main() {
    // 1. Oneshot Channel (Single-use RPC reply)
    let (tx, rx) = oneshot::channel::<String>();
    tokio::spawn(async move {
        let _ = tx.send("RPC Query Result: 200 OK".to_string());
    });
    println!("Oneshot received: {}", rx.await.unwrap());

    // 2. Watch Channel (Live Config Reloading)
    let (cfg_tx, mut cfg_rx) = watch::channel("v1_rate_limit=100");
    let listener = tokio::spawn(async move {
        if cfg_rx.changed().await.is_ok() {
            println!("Config hot-reloaded to: {}", *cfg_rx.borrow());
        }
    });
    cfg_tx.send("v2_rate_limit=250").unwrap();
    listener.await.unwrap();
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Actor shutdown signal বা live config reload-এর জন্য `watch` channel দারুণ, কারণ এতে
//    পুরনো মেসেজ জমে memory leak হওয়ার কোনো সুযোগ নেই।
