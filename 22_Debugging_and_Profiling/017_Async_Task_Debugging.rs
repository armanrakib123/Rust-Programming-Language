//! # 017: Async Task Debugging (`tokio-console` ও Blocking Detection)
//!
//! ## Setup for `tokio-console` (htop for Async Tasks!):
//! ```toml
//! # Cargo.toml:
//! [dependencies]
//! tokio = { version = "1", features = ["full", "tracing"] }
//! console-subscriber = "0.4"
//! ```
//! ```bash
//! # Compile with unstable tokio_unstable flag:
//! RUSTFLAGS="--cfg tokio_unstable" cargo run
//! # আরেক টার্মিনালে:
//! cargo install tokio-console && tokio-console
//! ```
//!
//! ## `tokio-console` কী দেখায়?
//! - কোন async task কতক্ষণ **Idle**, **Scheduled**, নাকি **Running (Busy)** আছে।
//! - কোন task `.await` ছাড়াই worker thread **Block** করে রেখেছে (Busy duration > few ms)!
//! - কোনো task **Lost waker** বা deadlock-এ চিরকাল অপেক্ষা করছে কিনা!

use std::time::{Duration, Instant};

/// Async worker starvation ডিবাগিং সিমুলেশন: কোন কাজ poll-এ বেশি সময় নিয়েছে তা শনাক্ত করা
pub fn detect_slow_poll<F: FnOnce()>(task_name: &str, budget: Duration, work: F) -> bool {
    let start = Instant::now();
    work();
    let elapsed = start.elapsed();
    let blocked = elapsed > budget;
    if blocked {
        println!("[WARN] Task '{}' blocked executor thread for {:?} (> {:?})", task_name, elapsed, budget);
    }
    blocked
}

fn main() {
    detect_slow_poll("fast_handler", Duration::from_millis(5), || {
        let _x = 1 + 1;
    });
    detect_slow_poll("cpu_heavy_handler", Duration::from_millis(5), || {
        std::thread::sleep(Duration::from_millis(12));
    });
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Async debugging rule: Poll duration যদি > 100 microseconds হতে শুরু করে, তবে tail latency
//    (p99) আকাশছোঁয়া হবে! ভারী কাজ `tokio::task::spawn_blocking`-এ পাঠান।
