//! # 008: `tokio::join!` & `tokio::try_join!` — Structured Concurrency
//!
//! ## Cargo.toml `[dependencies]`:
//! ```toml
//! [dependencies]
//! tokio = { version = "1", features = ["full"] }
//! ```
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! একটি BFF (Backend-for-Frontend) বা API Aggregator-এ যখন একটি user request-এর জন্য
//! একসাথে User Profile, Order History, এবং Recommendations আনতে হয়, তখন `tokio::spawn`
//! দিয়ে heap allocation ও `'static` lifetime-এর ঝামেলায় যাওয়ার চেয়ে **`tokio::join!`** এবং
//! **`tokio::try_join!`** ব্যবহার করা অনেক দ্রুত ও পরিচ্ছন্ন। এগুলো **একই task-এর ভেতরে**
//! একাধিক branch-কে concurrently poll করে, এমনকি local `&references` borrow করাও সম্ভব হয়!
//!
//! ## Core Concepts:
//! - **`tokio::join!`**: সবগুলো future সম্পন্ন হওয়া পর্যন্ত অপেক্ষা করে এবং tuple হিসেবে সবার ফলাফল দেয়।
//! - **`tokio::try_join!`**: সবগুলো future `Result<T, E>` রিটার্ন করলে এটি ব্যবহার হয়; **যেকোনো একটি
//!   `Err` হলে সাথে সাথেই বাকি running futures-কে cancel (drop) করে Error রিটার্ন করে (Fail-Fast)!**
//! - **Zero-Allocation**: `tokio::spawn`-এর মতো আলাদা task allocate করে না, `'static` লাগে না।

use std::time::{Duration, Instant};

#[derive(Debug, PartialEq)]
struct UserProfile {
    name: String,
}

#[derive(Debug, PartialEq)]
struct DashboardData {
    profile: UserProfile,
    cart_count: usize,
    notifications: Vec<String>,
}

async fn fetch_profile(user_id: u64) -> Result<UserProfile, String> {
    tokio::time::sleep(Duration::from_millis(25)).await;
    if user_id == 0 {
        return Err("Invalid user_id=0".into());
    }
    Ok(UserProfile {
        name: format!("Engineer_{}", user_id),
    })
}

async fn fetch_cart_count(_user_id: u64) -> Result<usize, String> {
    tokio::time::sleep(Duration::from_millis(20)).await;
    Ok(3)
}

async fn fetch_notifications(_user_id: u64) -> Result<Vec<String>, String> {
    tokio::time::sleep(Duration::from_millis(30)).await;
    Ok(vec!["PR #42 approved".into()])
}

/// `tokio::try_join!` ব্যবহার করে ৩টি downstream call একসাথে (concurrently) চালায়।
/// মোট সময় = max(25, 20, 30) = ~30ms (sequential হলে 75ms লাগত!)।
async fn load_dashboard(user_id: u64) -> Result<DashboardData, String> {
    let (profile, cart_count, notifications) = tokio::try_join!(
        fetch_profile(user_id),
        fetch_cart_count(user_id),
        fetch_notifications(user_id)
    )?;

    Ok(DashboardData {
        profile,
        cart_count,
        notifications,
    })
}

/// `tokio::join!` ব্যবহার করে heterogeneous non-Result futures একসাথে চালানো।
async fn gather_diagnostics(tag: &str) -> (String, u32) {
    // লক্ষ্য করুন: `tag` (&str) `'static` নয়, তবুও `join!` local borrow অনুমোদন করে!
    let a = async {
        tokio::time::sleep(Duration::from_millis(10)).await;
        format!("diag:{}", tag)
    };
    let b = async {
        tokio::time::sleep(Duration::from_millis(10)).await;
        200u32
    };
    tokio::join!(a, b)
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let dash = load_dashboard(7).await.expect("Dashboard failed");
    println!("Dashboard loaded in {:?}: {:?}", start.elapsed(), dash);

    // Fail-fast demo: user_id = 0 দিলে `fetch_profile` fail হবে এবং বাকি calls cancel হবে
    let err = load_dashboard(0).await.unwrap_err();
    println!("Fail-fast error from try_join!: {}", err);

    let diag = gather_diagnostics("health").await;
    println!("Diagnostics: {:?}", diag);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_try_join_success_and_fail_fast() {
        let ok = load_dashboard(42).await.unwrap();
        assert_eq!(ok.profile.name, "Engineer_42");
        assert_eq!(ok.cart_count, 3);

        let err = load_dashboard(0).await.unwrap_err();
        assert_eq!(err, "Invalid user_id=0");
    }

    #[tokio::test]
    async fn test_join_with_borrowed_reference() {
        let (msg, code) = gather_diagnostics("api").await;
        assert_eq!(msg, "diag:api");
        assert_eq!(code, 200);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `join!` vs `spawn`: `tokio::join!` একটিই task-এ (একটি CPU core-এ) সব branches multiplex করে।
//    তাই আপনার যদি multi-core parallelism লাগে (যেমন heavy computation), তবে `tokio::spawn`
//    ব্যবহার করুন; আর I/O multiplexing ও borrowed refs-এর জন্য `tokio::join!` সেরা।
// 2. Pitfall: `tokio::join!` অনেকগুলো বড় future একসাথে stack-এ রাখে, ফলে task struct-এর size
//    বেড়ে যেতে পারে (Stack Overflow ঝুঁকি); খুব বড় সংখ্যক dynamic futures-এর জন্য `JoinSet` ব্যবহার করুন।
