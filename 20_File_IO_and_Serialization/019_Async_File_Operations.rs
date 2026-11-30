//! # 019: Async File Operations (টোকিও দিয়ে অ্যাসিঙ্ক ফাইল অপারেশন)
//!
//! ## Cargo.toml Dependencies:
//! ```toml
//! [dependencies]
//! tokio = { version = "1", features = ["full"] }
//! ```
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - ক্লাসিক্যাল ওএস ফাইল আই/ও সবসময় ব্লক করে। একটি ওয়েব সার্ভারে সিনক্রোনাস ফাইল রিড করলে
//!   টোকিও এক্সিকিউটরের থ্রেড ব্লক হয়ে পুরো সিস্টেমের থ্রুপুট কমে যেতে পারে।
//! - `tokio::fs` ব্যাকগ্রাউন্ড থ্রেড পুলে (`spawn_blocking`) ফাইল আই/ও পরিচালনা করে।

/*
// === Real Tokio Usage ===
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub async fn read_file_async(path: &str) -> tokio::io::Result<Vec<u8>> {
    let mut file = File::open(path).await?;
    let mut contents = Vec::new();
    file.read_to_end(&mut contents).await?;
    Ok(contents)
}
*/

// Standalone Conceptual Model: Thread Pool File Worker
use std::sync::mpsc;
use std::thread;

pub fn async_file_read_simulated(path: &'static str, cb: impl FnOnce(String) + Send + 'static) {
    thread::spawn(move || {
        // ব্যাকগ্রাউন্ড থ্রেডে ব্লকিং কাজ করা
        let data = format!("Data from simulated async file '{}'", path);
        cb(data);
    });
}

fn main() {
    let (tx, rx) = mpsc::channel();
    async_file_read_simulated("server.log", move |res| {
        tx.send(res).unwrap();
    });

    println!("Main thread continues non-blocking work...");
    let result = rx.recv().unwrap();
    println!("Received async callback: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_async_worker_pattern() {
        let (tx, rx) = mpsc::channel();
        async_file_read_simulated("test.txt", move |data| {
            tx.send(data).unwrap();
        });
        assert!(rx.recv().unwrap().contains("test.txt"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Linux io_uring vs Thread-Pool: টোকিওর `tokio::fs` বর্তমানে থ্রেড-পুল ব্যবহার করে।
//    আধুনিক লিনাক্সে জিরো-ওভারহেড ট্রু-অ্যাসিঙ্ক ফাইল আই/ও-এর জন্য `io_uring` ব্যবহৃত হচ্ছে।
