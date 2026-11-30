//! # 016: Tokio Interval (`tokio::time::interval` ও `MissedTickBehavior`)
//!
//! ## Cargo.toml Dependency:
//! ```toml
//! [dependencies]
//! tokio = { version = "1", features = ["full"] }
//! ```
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Background health checks, cache TTL cleanup, metrics flushing, ও heartbeat পাঠাতে
//!   `sleep` লুপের বদলে `tokio::time::interval` ব্যবহার করলে drift মুক্ত fixed-rate পাওয়া যায়।

use std::time::Duration;
use tokio::time::{interval, MissedTickBehavior};

#[tokio::main]
async fn main() {
    let mut ticker = interval(Duration::from_millis(30));
    // যদি কোনো কাজ করতে দেরি হয়, তবে মিস হওয়া tick-গুলো burst আকারে না চালিয়ে skip করবো:
    ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);

    for tick_num in 1..=4 {
        ticker.tick().await;
        println!("Heartbeat tick #{}", tick_num);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Default `MissedTickBehavior::Burst`: কাজ ধীর হলে পরপর মিস হওয়া tick একসাথে ফায়ার হয়ে
//    CPU/DB-তে "Thundering Herd" বানাতে পারে! Production cron/heartbeat-এ `Skip` বা `Delay` দিন।
