//! # 010: `tokio::sync::Mutex` vs `std::sync::Mutex` in Async Rust
//!
//! ## Cargo.toml `[dependencies]`:
//! ```toml
//! [dependencies]
//! tokio = { version = "1", features = ["full"] }
//! ```
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! Async Rust-এ সবচেয়ে বড় ভুলগুলোর একটি হলো `std::sync::MutexGuard` ধরে রেখে `.await` করা —
//! যা পুরো Tokio executor thread-কে block করে **Deadlock** ঘটাতে পারে!
//! তাই কখন `std::sync::Mutex` ব্যবহার করা ভালো (হ্যাঁ, বেশিরভাগ সময় `std::sync::Mutex`-ই সেরা!)
//! এবং কখন **`tokio::sync::Mutex`** অপরিহার্য তা পরিষ্কারভাবে জানা দরকার।
//!
//! ## Core Concepts:
//! - **`std::sync::Mutex`**: যখন lock ধরে `.await` করার দরকার নেই (যেমন memory-তে `HashMap` update)।
//!   এটি অনেক দ্রুত এবং সস্তা; শুধু `.await`-এর আগেই guard drop করতে হবে।
//! - **`tokio::sync::Mutex`**: যখন lock ধরে রেখেই ভেতরে `.await` করতেই হবে (যেমন shared network
//!   connection বা async DB transaction serialize করা)। এর guard `Send` এবং lock অপেক্ষায়
//!   থাকা অবস্থায় task-টি yield হয় (OS thread block হয় না)।

use std::collections::HashMap;
use std::sync::{Arc, Mutex as StdMutex};
use std::time::Duration;
use tokio::sync::Mutex as AsyncMutex;

/// উদাহরণ ১: High-performance In-Memory Cache — এখানে `std::sync::Mutex` সেরা!
/// কারণ ডেটা পড়া/লেখা nanosecond-এ শেষ হয় এবং ভেতরে কোনো `.await` নেই।
struct FastInMemoryCache {
    map: StdMutex<HashMap<String, String>>,
}

impl FastInMemoryCache {
    fn new() -> Self {
        Self {
            map: StdMutex::new(HashMap::new()),
        }
    }

    async fn get_or_fetch(&self, key: &str) -> String {
        // ১. Sync mutex নিয়ে দ্রুত check করি এবং `.await`-এর আগেই guard drop করি!
        {
            let guard = self.map.lock().unwrap();
            if let Some(val) = guard.get(key) {
                return val.clone();
            }
        } // <-- `guard` এখানে drop হয়ে গেছে, তাই নিচের `.await` সম্পূর্ণ নিরাপদ!

        // ২. Async I/O simulation (lock ছাড়াই!)
        tokio::time::sleep(Duration::from_millis(10)).await;
        let fetched = format!("value_for_{}", key);

        // ৩. আবার ছোট scope-এ lock নিয়ে insert করি
        let mut guard = self.map.lock().unwrap();
        guard.insert(key.to_string(), fetched.clone());
        fetched
    }
}

/// উদাহরণ ২: Shared Async Resource (যেমন একটি single RPC socket বা sequential DB client)
/// যেখানে lock ধরে রেখে ভেতরে `.await` করতে হয় — এখানে `tokio::sync::Mutex` আবশ্যক!
struct SerializedRpcClient {
    connection_state: AsyncMutex<Vec<String>>,
}

impl SerializedRpcClient {
    fn new() -> Self {
        Self {
            connection_state: AsyncMutex::new(Vec::new()),
        }
    }

    async fn send_command(&self, cmd: &str) -> usize {
        // `.lock().await` OS thread block না করে task-কে asynchronously wait করায়
        let mut log = self.connection_state.lock().await;
        // Lock ধরা অবস্থায় `.await` করা এখানে ১০০% নিরাপদ ও `Send`!
        tokio::time::sleep(Duration::from_millis(5)).await;
        log.push(cmd.to_string());
        log.len()
    }
}

#[tokio::main]
async fn main() {
    let cache = Arc::new(FastInMemoryCache::new());
    let val1 = cache.get_or_fetch("user:1").await;
    let val2 = cache.get_or_fetch("user:1").await;
    println!("Cache results: {}, {}", val1, val2);

    let client = Arc::new(SerializedRpcClient::new());
    let mut handles = Vec::new();
    for i in 0..4 {
        let c = Arc::clone(&client);
        handles.push(tokio::spawn(async move {
            c.send_command(&format!("CMD_{}", i)).await
        }));
    }
    for h in handles {
        let count = h.await.unwrap();
        println!("RPC log count after command: {}", count);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_std_mutex_cache_and_async_mutex_client() {
        let cache = FastInMemoryCache::new();
        assert_eq!(cache.get_or_fetch("k1").await, "value_for_k1");
        assert_eq!(cache.get_or_fetch("k1").await, "value_for_k1");

        let client = Arc::new(SerializedRpcClient::new());
        let (a, b) = tokio::join!(client.send_command("A"), client.send_command("B"));
        assert!(a == 1 || b == 1);
        assert_eq!(client.connection_state.lock().await.len(), 2);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Tokio Official Docs Rule: Lock-এর ভেতর `.await` না থাকলে `tokio::sync::Mutex`-এর বদলে
//    `std::sync::Mutex` (বা `parking_lot::Mutex`) ব্যবহার করুন — কারণ `tokio::sync::Mutex`-এ
//    internal async queue ও waker bookkeeping থাকে যা pure CPU critical section-এ ধীরগতির।
// 2. Actor Pattern Alternative: `tokio::sync::Mutex<Resource>`-এর চেয়েও ভালো pattern হলো
//    Resource-টির মালিক একটি dedicated task-কে বানানো এবং `tokio::sync::mpsc` দিয়ে মেসেজ পাঠানো!
// 3. Cancellation Safety: `tokio::sync::Mutex::lock().await` যদি `select!`-এ cancel হয়,
//    তবে lock অর্জিত হয় না; তবে lock পাওয়ার পর ভেতরের `.await` cancel হলে partial state-এ unlock হতে পারে!
