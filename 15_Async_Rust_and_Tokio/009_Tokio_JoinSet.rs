//! # 009: `tokio::task::JoinSet` — Dynamic Task Pool & Cancellation
//!
//! ## Cargo.toml `[dependencies]`:
//! ```toml
//! [dependencies]
//! tokio = { version = "1", features = ["full"] }
//! ```
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! `tokio::join!` কেবল compile-time-এ জানা নির্দিষ্ট সংখ্যক (fixed) futures-এর জন্য কাজ করে।
//! কিন্তু যখন আপনার কাছে dynamic সংখ্যক `N`টি URL fetch বা database shard query থাকে, এবং আপনি
//! চান (১) যেগুলো আগে শেষ হবে সেগুলো **completion order**-এ stream আকারে পেতে, (২) ভুল হলে
//! **`abort_all()`** দিয়ে বাকি সব চলমান task মুহূর্তেই cancel করতে, অথবা (৩) drop হলে সব child
//! task স্বয়ংক্রিয়ভাবে cancel হোক (Structured Concurrency) — তখন **`JoinSet`** সেরা সমাধান!
//!
//! ## Core Concepts:
//! - **`JoinSet<T>`**: Spawned tasks-এর একটি dynamic collection।
//! - **`join_next().await`**: যে task-টি সবার আগে শেষ হয় তার ফলাফল রিটার্ন করে (Completion order!)।
//! - **Auto-Abort on Drop**: `JoinSet` drop হলে এর ভেতরের সব অসম্পূর্ণ task স্বয়ংক্রিয়ভাবে abort হয় (no orphan tasks!)।

use std::time::Duration;
use tokio::task::JoinSet;

/// বিভিন্ন shard থেকে ডেটা এনে প্রথম `required` সংখ্যক সফল ফলাফল পেলেই বাকিগুলো cancel করে।
/// (Hedged Requests / Scatter-Gather-এর classic Google pattern!)
async fn scatter_gather_shards(delays_ms: Vec<u64>, required_quorum: usize) -> Vec<(usize, u64)> {
    let mut set = JoinSet::new();

    for (shard_id, delay) in delays_ms.into_iter().enumerate() {
        set.spawn(async move {
            tokio::time::sleep(Duration::from_millis(delay)).await;
            (shard_id, delay)
        });
    }

    let mut results = Vec::new();
    // যে shard আগে উত্তর দেবে সে-ই আগে আসবে!
    while let Some(res) = set.join_next().await {
        match res {
            Ok(data) => {
                results.push(data);
                if results.len() >= required_quorum {
                    // Quorum পূর্ণ হয়েছে! বাকি ধীর shard-গুলো cancel করছি যাতে resource বাঁচে
                    set.abort_all();
                    break;
                }
            }
            Err(join_err) => {
                eprintln!("Shard task error: {}", join_err);
            }
        }
    }

    results
}

/// Concurrency-bounded JoinSet: একসাথে সর্বোচ্চ `max_concurrent` task চালায়।
async fn process_with_concurrency_limit(items: Vec<i32>, max_concurrent: usize) -> Vec<i32> {
    let mut set = JoinSet::new();
    let mut iter = items.into_iter();
    let mut out = Vec::new();

    // শুরুতে max_concurrent সংখ্যক task চালু করি
    for _ in 0..max_concurrent {
        if let Some(item) = iter.next() {
            set.spawn(async move {
                tokio::time::sleep(Duration::from_millis(5)).await;
                item * 2
            });
        }
    }

    // একটি শেষ হলে নতুন আরেকটি enqueue করি (Sliding Window!)
    while let Some(res) = set.join_next().await {
        if let Ok(val) = res {
            out.push(val);
        }
        if let Some(next_item) = iter.next() {
            set.spawn(async move {
                tokio::time::sleep(Duration::from_millis(5)).await;
                next_item * 2
            });
        }
    }
    out
}

#[tokio::main]
async fn main() {
    // 5টি shard, আমরা দ্রুততম 2টির উত্তর পেলেই থেমে যাব!
    let quorum = scatter_gather_shards(vec![80, 15, 60, 5, 100], 2).await;
    println!("Fastest 2 shards (completion order): {:?}", quorum);

    let processed = process_with_concurrency_limit(vec![1, 2, 3, 4, 5], 2).await;
    println!("Bounded concurrency results: {:?}", processed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_scatter_gather_quorum_aborts_slow_shards() {
        let res = scatter_gather_shards(vec![200, 10, 300, 5], 2).await;
        assert_eq!(res.len(), 2);
        // দ্রুততম দুটি shard (id 3: 5ms এবং id 1: 10ms) আসা উচিত
        let ids: Vec<usize> = res.iter().map(|(id, _)| *id).collect();
        assert!(ids.contains(&3) && ids.contains(&1));
    }

    #[tokio::test]
    async fn test_bounded_join_set() {
        let mut res = process_with_concurrency_limit(vec![1, 2, 3, 4], 2).await;
        res.sort();
        assert_eq!(res, vec![2, 4, 6, 8]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Orphan Task Prevention: `Vec<JoinHandle>` ব্যবহার করে আপনি যদি মাঝপথে return বা `?` করেন,
//    তবে spawned tasks background-এ চলতেই থাকে (task leak!)। `JoinSet` drop হওয়া মাত্রই
//    সব বাকি task abort করে — এটিই true Structured Concurrency।
// 2. `futures::stream::FuturesUnordered` vs `JoinSet`: `JoinSet` প্রতিটি task-কে multi-core
//    runtime-এ সত্যিকারভাবে parallel-এ চালায় (`tokio::spawn`-এর মতো), আর `FuturesUnordered`
//    একটি single task-এর ভেতরেই poll করে।
