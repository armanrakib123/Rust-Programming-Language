//! # 017: Async Error Handling (`Result`, `try_join!`, এবং `JoinError`)
//!
//! ## Cargo.toml Dependency:
//! ```toml
//! [dependencies]
//! tokio = { version = "1", features = ["full"] }
//! ```
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - সমান্তরাল একাধিক async I/O কল (যেমন User Profile + Order History)-এর যেকোনো একটি ব্যর্থ
//!   হলেই সাথে সাথে অন্যগুলো বাতিল করে error রিটার্ন করতে `tokio::try_join!` ব্যবহৃত হয়!

use std::fmt;

#[derive(Debug)]
pub enum ServiceError {
    UpstreamTimeout,
    NotFound(String),
}

impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ServiceError::UpstreamTimeout => write!(f, "Upstream timed out"),
            ServiceError::NotFound(id) => write!(f, "Resource not found: {}", id),
        }
    }
}
impl std::error::Error for ServiceError {}

async fn fetch_user(id: u64) -> Result<String, ServiceError> {
    if id == 0 {
        return Err(ServiceError::NotFound("user-0".into()));
    }
    Ok(format!("User({})", id))
}

async fn fetch_permissions(id: u64) -> Result<Vec<&'static str>, ServiceError> {
    Ok(vec!["READ", if id == 1 { "ADMIN" } else { "USER" }])
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // try_join! দুটি future একসাথে চালায় এবং একটি Err দিলে অন্যটি cancel করে Err ফেরত দেয়
    let (user, perms) = tokio::try_join!(fetch_user(1), fetch_permissions(1))?;
    println!("Loaded: {} with {:?}", user, perms);

    if let Err(e) = tokio::try_join!(fetch_user(0), fetch_permissions(0)) {
        println!("Expected fast failure: {}", e);
    }
    Ok(())
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `tokio::spawn` করা task panic করলে তা `JoinHandle`-এ `Err(JoinError)` হিসেবে ধরা পড়ে
//    (পুরো প্রক্রিয়া crash করে না, যদি না আপনি `.unwrap()` করেন!)।
