//! # 017_Retry_and_Timeout: Retry and Timeout Strategies (এক্সপোনেনশিয়াল ব্যাকঅফ ও জিটার)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - নেটওয়ার্ক ফ্লিকারে রিকোয়েস্ট রিট্রাই এবং থান্ডারিং হার্ড এড়াতে জ্যামিতিক ব্যাকঅফ।
//!
use std::time::Duration;

pub fn calculate_backoff(attempt: u32, base_ms: u64, max_ms: u64) -> Duration {
    let factor = 2u64.saturating_pow(attempt);
    let millis = (base_ms * factor).min(max_ms);
    Duration::from_millis(millis)
}

fn main() {
    for a in 0..5 {
        println!("Attempt {}: wait {:?}", a, calculate_backoff(a, 100, 2000));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Full Jitter: `sleep(random(0, min(max_backoff, base * 2^attempt)))`।
