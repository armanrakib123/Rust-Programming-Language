//! # 018: Async Task Cancellation & Cancellation Safety
//!
//! ## Cargo.toml Dependency:
//! ```toml
//! [dependencies]
//! tokio = { version = "1", features = ["full"] }
//! ```
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - `tokio::select!` ব্যবহার করলে যে শাখাটি হেরে যায় তার Future মাঝপথে **Drop (Cancel)** হয়!
//! - যদি সেই Future-এ আংশিক read করা ডেটা থাকে, তবে তা হারিয়ে যেতে পারে — একেই **Cancellation Safety** বলে!

use std::time::Duration;
use tokio::select;
use tokio::sync::mpsc;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel::<String>(4);
    let (shutdown_tx, mut shutdown_rx) = tokio::sync::oneshot::channel::<()>();

    tokio::spawn(async move {
        let _ = tx.send("Job-A".into()).await;
        sleep(Duration::from_millis(20)).await;
        let _ = shutdown_tx.send(());
    });

    // `rx.recv()` cancel-safe! অর্থাৎ select!-এ অন্য শাখা জিতলেও channel-এর কোনো মেসেজ হারায় না।
    loop {
        select! {
            Some(job) = rx.recv() => {
                println!("Processing job: {}", job);
            }
            _ = &mut shutdown_rx => {
                println!("Shutdown signal received! Exiting event loop gracefully.");
                break;
            }
        }
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `select!` লুপের ভেতরে `sleep(...)` বা ভবিষ্যৎ বারবার তৈরি করলে প্রতিবার টাইমার রিসেট হয়!
//    তাই loop-এর বাইরে `tokio::pin!(let timer = sleep(...));` করে ভেতরে `&mut timer` ব্যবহার করুন।
// 2. Graceful Shutdown: `tokio_util::sync::CancellationToken` হলো hierarchy-সহ graceful shutdown-এর
//    production standard।
