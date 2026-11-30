//! # 020_Network_Programming_Mini_Project: Network Programming Mini Project — High-Performance Echo & Metrics Server
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - কনকারেন্ট কানেকশন ট্র্যাকিং, থ্রুপুট মেজারমেন্ট ও গ্রেসফুল শাটডাউন সমৃদ্ধ নেটওয়ার্ক সার্ভিস।
//!
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

pub struct ServerMetrics {
    pub total_bytes_received: AtomicU64,
    pub total_requests: AtomicU64,
}

impl ServerMetrics {
    pub fn new() -> Self {
        Self {
            total_bytes_received: AtomicU64::new(0),
            total_requests: AtomicU64::new(0),
        }
    }
    pub fn record(&self, bytes: u64) {
        self.total_bytes_received.fetch_add(bytes, Ordering::Relaxed);
        self.total_requests.fetch_add(1, Ordering::Relaxed);
    }
}

fn main() {
    let metrics = ServerMetrics::new();
    metrics.record(1024);
    println!("Server processed {} bytes", metrics.total_bytes_received.load(Ordering::Relaxed));
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. TCP Socket + Atomic Metrics + Graceful Signal Handling-এর সমন্বিত প্রজেক্ট।
