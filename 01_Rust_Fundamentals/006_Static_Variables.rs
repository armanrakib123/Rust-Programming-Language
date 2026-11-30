//! # 006: Static Variables (স্ট্যাটিক ভেরিয়েবল এবং গ্লোবাল স্টেট)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! কনকারেন্ট সিস্টেমে গ্লোবাল স্টেট (যেমন Request Counter, Global Config, Singleton)
//! রেস কন্ডিশন (Data Race)-এর সবচেয়ে বড় উৎস। `static` ভেরিয়েবলের লাইফটাইম `'static`
//! এবং এটি বাইনারির ডেটা সেগমেন্টে একটি স্থির মেমোরি অ্যাড্রেসে থাকে।
//! Rust কীভাবে `Atomic*` বা `OnceLock` দিয়ে **Thread-safe** গ্লোবাল স্টেট নিশ্চিত করে তা জানা অপরিহার্য।
//!
//! ## Core Concepts
//! - `static NAME: Type = value;` -> ফিক্সড মেমোরি অ্যাড্রেস, পুরো প্রোগ্রামের আয়ুষ্কাল জুড়ে বেঁচে থাকে।
//! - `static mut`: ডেটা রেসের ঝুঁকির কারণে পড়া ও লেখা `unsafe` (প্রোডাকশনে এড়িয়ে চলুন!)।
//! - Thread-safe Alternatives: `AtomicUsize`, `std::sync::OnceLock` (Rust 1.70+), `Mutex<T>`।

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;

/// সম্পূর্ণ প্রোগ্রামের জন্য একটি অপরিবর্তনীয় স্ট্যাটিক স্ট্রিং স্লাইস।
static SERVICE_NAME: &str = "auth-gateway-v2";

/// লক-ফ্রি থ্রেড-সেফ গ্লোবাল রিকোয়েস্ট কাউন্টার (`unsafe` ছাড়াই mutable global state!)।
static REQUEST_COUNTER: AtomicU64 = AtomicU64::new(0);

/// রানটাইমে একবার (Lazy) ইনিশিয়ালাইজ হওয়া থ্রেড-সেফ গ্লোবাল কনফিগারেশন।
static GLOBAL_REGION: OnceLock<String> = OnceLock::new();

fn next_request_id() -> u64 {
    // Relaxed ordering যথেষ্ট যখন আমরা শুধু ইউনিক ইনক্রিমেন্টাল আইডি চাই
    REQUEST_COUNTER.fetch_add(1, Ordering::Relaxed) + 1
}

fn get_region() -> &'static str {
    GLOBAL_REGION
        .get_or_init(|| String::from("asia-south1"))
        .as_str()
}

fn main() {
    println!("Service: {} (addr: {:p})", SERVICE_NAME, &SERVICE_NAME);
    println!("Region: {}", get_region());

    let id1 = next_request_id();
    let id2 = next_request_id();
    println!("Generated Request IDs: {}, {}", id1, id2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_static_address_is_fixed() {
        let p1: *const &str = &SERVICE_NAME;
        let p2: *const &str = &SERVICE_NAME;
        assert_eq!(p1, p2);
    }

    #[test]
    fn test_atomic_counter_increments_monotonically() {
        let first = next_request_id();
        let second = next_request_id();
        assert!(second > first);
    }

    #[test]
    fn test_once_lock_initialization() {
        assert_eq!(get_region(), "asia-south1");
        assert_eq!(get_region(), "asia-south1");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Never use `static mut` in Production: Rust 2024 edition-এ `static mut`-এর রেফারেন্স
//    নেওয়াও আরও কঠোর করা হয়েছে কারণ মাল্টি-থ্রেডে এটি Undefined Behavior (UB) ঘটাতে পারে।
//    সর্বদা `Atomic*`, `Mutex`, `RwLock`, বা `OnceLock` ব্যবহার করুন।
// 2. `OnceLock` vs `lazy_static!`: Rust 1.70+ থেকে `std::sync::OnceLock` স্ট্যান্ডার্ড লাইব্রেরিতেই
//    আছে; তাই আধুনিক কোডে আলাদা `lazy_static` ক্রেটের প্রয়োজন পড়ে না।
// 3. `Drop` on Statics: স্ট্যাটিক ভেরিয়েবলের `Drop` প্রোগ্রাম বন্ধ হওয়ার সময় রান হয় না!
