//! # 020: Tokio Async Mini Project — Concurrent Web/Task Fetcher with Timeout, Semaphores & Graceful Shutdown
//!
//! ## Cargo.toml Dependency:
//! ```toml
//! [dependencies]
//! tokio = { version = "1", features = ["full"] }
//! ```
//!
//! ## প্রজেক্টের আর্কিটেকচার:
//! - `Semaphore` দিয়ে max concurrency (e.g., 3 concurrent requests) নিয়ন্ত্রণ
//! - `tokio::time::timeout` দিয়ে প্রতি টাস্কে SLA budget (100ms)
//! - `JoinSet` দিয়ে সব concurrent task সংগ্রহ ও aggregate metrics প্রিন্ট

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};

#[derive(Debug)]
pub struct FetchOutcome {
    pub target: String,
    pub latency_ms: u64,
    pub status: Result<&'static str, &'static str>,
}

async fn simulated_http_call(target: &str, delay_ms: u64) -> Result<&'static str, &'static str> {
    sleep(Duration::from_millis(delay_ms)).await;
    if target.contains("broken") {
        Err("502 Bad Gateway")
    } else {
        Ok("200 OK")
    }
}

#[tokio::main]
async fn main() {
    let targets = vec![
        ("svc-auth", 20),
        ("svc-users", 40),
        ("svc-orders-slow", 150), // 100ms timeout-এ ফেল করবে
        ("svc-broken", 15),
        ("svc-payments", 30),
    ];

    let max_concurrent = Arc::new(Semaphore::new(3));
    let mut set = JoinSet::new();

    for (name, delay) in targets {
        let sem = Arc::clone(&max_concurrent);
        let target = name.to_string();
        set.spawn(async move {
            // Permit পাওয়া পর্যন্ত অপেক্ষা (bounded concurrency)
            let _permit = sem.acquire_owned().await.unwrap();
            let res = match timeout(Duration::from_millis(100), simulated_http_call(&target, delay)).await {
                Ok(inner) => inner,
                Err(_) => Err("504 Timeout"),
            };
            FetchOutcome {
                target,
                latency_ms: delay,
                status: res,
            }
        });
    }

    let mut ok_count = 0;
    while let Some(joined) = set.join_next().await {
        if let Ok(outcome) = joined {
            if outcome.status.is_ok() {
                ok_count += 1;
            }
            println!("{:?}", outcome);
        }
    }
    println!("Summary: {}/5 requests succeeded", ok_count);
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `sem.acquire_owned().await` ব্যবহার করলে permit `'static` হয়ে spawned task-এর ভেতরে move
//    করা যায় এবং task শেষ/cancel হলেই permit অটো release হয়!
