//! # 003_TCP_Connection_Handling: TCP Connection Handling (মাল্টি-থ্রেডেড কানেকশন হ্যান্ডলিং)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - প্রতিটি ক্লায়েন্ট কানেকশনের জন্য থ্রেড পুল বা ওয়ার্কার দিয়ে কনকারেন্ট কানেকশন সামলানো।
//!
use std::net::TcpStream;
use std::sync::atomic::{AtomicUsize, Ordering};

pub static ACTIVE_CONNECTIONS: AtomicUsize = AtomicUsize::new(0);

pub struct ConnectionGuard;
impl ConnectionGuard {
    pub fn new() -> Self {
        ACTIVE_CONNECTIONS.fetch_add(1, Ordering::SeqCst);
        Self
    }
}
impl Drop for ConnectionGuard {
    fn drop(&mut self) {
        ACTIVE_CONNECTIONS.fetch_sub(1, Ordering::SeqCst);
    }
}

fn main() {
    let _g = ConnectionGuard::new();
    println!("Active connections: {}", ACTIVE_CONNECTIONS.load(Ordering::SeqCst));
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. C10K প্রবলেমে প্রতি সোকেটে ১টি করে থ্রেড স্পন করলে মেমোরি শেষ হয়ে যায়, তাই ইভেন্ট লুপ (epoll/kqueue) ব্যবহৃত হয়।
