//! # 011: Async RwLock (`tokio::sync::RwLock`)
//!
//! ## Cargo.toml Dependency:
//! ```toml
//! [dependencies]
//! tokio = { version = "1", features = ["full"] }
//! ```
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Read-heavy async services (যেমন in-memory routing cache, dynamic rate-limit rules)-এ
//!   `.await` জুড়ে lock ধরে রাখতে হলে `tokio::sync::RwLock` ব্যবহার করতে হয়।
//! - আর যদি শুধু map থেকে ১টি মান পড়ে সাথে সাথে ছেড়ে দেন (`.await` ছাড়াই), তবে `std::sync::RwLock` দ্রুততর!

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct RoutingTable {
    routes: Arc<RwLock<HashMap<String, String>>>,
}

impl RoutingTable {
    pub fn new() -> Self {
        Self {
            routes: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn update_route(&self, path: &str, upstream: &str) {
        let mut w = self.routes.write().await;
        w.insert(path.to_string(), upstream.to_string());
    }

    pub async fn resolve(&self, path: &str) -> Option<String> {
        let r = self.routes.read().await;
        r.get(path).cloned()
    }
}

#[tokio::main]
async fn main() {
    let table = RoutingTable::new();
    table.update_route("/api/users", "http://users-svc:8080").await;

    let t1 = table.clone();
    let t2 = table.clone();
    let (a, b) = tokio::join!(t1.resolve("/api/users"), t2.resolve("/api/orders"));
    println!("Resolved routes: {:?}, {:?}", a, b);
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `tokio::sync::RwLock` write-preferring (fair): একজন writer অপেক্ষা করলে নতুন reader-রা
//    queue-তে ঢোকে, ফলে **write starvation** হয় না (যা অনেক OS `std::sync::RwLock`-এ ঘটে)!
