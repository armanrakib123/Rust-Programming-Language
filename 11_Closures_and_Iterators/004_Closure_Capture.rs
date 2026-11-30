//! # Closure Capture Mechanics (ক্লোজার কীভাবে পরিবেশ ক্যাপচার করে)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Rust 2021 Edition-এ একটি বড় পরিবর্তন এসেছে: **Disjoint Field Capture (RFC 2229)**!
//!   আগে কোনো ক্লোজার `self.field` ব্যবহার করলে পুরো `self` struct-টিকেই capture করতো,
//!   যার ফলে অন্য field-এ borrow checker conflict হতো। Rust 2021+ কেবল ব্যবহৃত field-টিকেই
//!   capture করে!
//!
//! Core Concepts:
//! - ক্লোজার তার body-তে ভেরিয়েবল কীভাবে ব্যবহার হচ্ছে তা দেখে স্বয়ংক্রিয়ভাবে ন্যূনতম
//!   প্রয়োজনীয় capture mode বেছে নেয়:
//!   1. Immutable borrow (`&T`) — শুধু পড়লে।
//!   2. Mutable borrow (`&mut T`) — mutate করলে।
//!   3. By value / Move (`T`) — ownership consume করলে (যেমন `drop(x)` বা `x` রিটার্ন করলে)।
//!
//! Time & Space Complexity:
//! - Borrow capture: কেবল একটি pointer (8 bytes) capture struct-এ রাখে।
//! - Disjoint field capture: অপ্রয়োজনীয় clone বা borrow-split workaround এড়ায়।

#[derive(Debug)]
pub struct ConnectionConfig {
    pub host: String,
    pub port: u16,
    pub retries: u32,
}

/// Rust 2021+ Disjoint Field Capture প্রদর্শনী:
/// একটি ক্লোজার `cfg.host` move/borrow করলেও `cfg.port` স্বাধীনভাবে ব্যবহৃত হতে পারে!
pub fn disjoint_capture_demo(mut cfg: ConnectionConfig) -> (String, u16) {
    // এই ক্লোজারটি শুধু `cfg.host` field-টি consume (move) করে, পুরো `cfg` নয়!
    let take_host = || cfg.host;

    // যেহেতু শুধু `cfg.host` captured, আমরা এখনো `cfg.port` পড়তে ও বদলাতে পারি!
    cfg.port += 1;
    let updated_port = cfg.port;

    let taken_host = take_host();
    (taken_host, updated_port)
}

fn main() {
    // ১. বাইরের ভেরিয়েবল ৩টি ভিন্ন উপায়ে capture করা
    let read_only = String::from("metrics-cluster");
    let mut counter = 0;
    let consumable = vec![1, 2, 3];

    // Immutable borrow (`&read_only`)
    let print_cluster = || println!("Cluster: {}", read_only);
    print_cluster();
    // এখনো `read_only` পড়া যাবে কারণ এটি শুধু `&` borrow হয়েছিল
    println!("Still accessible outside: {}", read_only);

    // Mutable borrow (`&mut counter`)
    let mut inc = || counter += 1;
    inc();
    inc();
    println!("Counter after 2 calls: {}", counter);

    // By-value capture (`consumable` ক্লোজারের ভেতর move হয়ে গেছে `into_iter` এর কারণে)
    let consume_vec = || consumable.into_iter().sum::<i32>();
    println!("Consumed sum: {}", consume_vec());
    // নিচের লাইনটি এখন compile হবে না কারণ `consumable` move হয়ে গেছে:
    // println!("{:?}", consumable);

    // ২. Disjoint field capture demo
    let cfg = ConnectionConfig {
        host: String::from("db.prod.local"),
        port: 5432,
        retries: 3,
    };
    let (h, p) = disjoint_capture_demo(cfg);
    println!("Disjoint capture -> host: {}, updated port: {}", h, p);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_disjoint_field_capture() {
        let cfg = ConnectionConfig {
            host: String::from("localhost"),
            port: 8000,
            retries: 1,
        };
        let (h, p) = disjoint_capture_demo(cfg);
        assert_eq!(h, "localhost");
        assert_eq!(p, 8001);
    }

    #[test]
    fn test_capture_by_ref_allows_multiple_reads() {
        let label = String::from("v1");
        let c = || format!("{}-api", label);
        assert_eq!(c(), "v1-api");
        assert_eq!(label, "v1"); // Ownership এখনো caller-এর কাছে
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Copy Types vs Move Types: কোনো `Copy` type (যেমন `i32`) ক্লোজারে by-value ব্যবহার করলে
//    আসলে মূল ভেরিয়েবলটির একটি copy যায় (বা `&i32` borrow হয়), ফলে বাইরের ভেরিয়েবল invalid হয় না।
//    কিন্তু `String` বা `Vec`-এ ownership move হয়!
// 2. Borrow Lifetime: ক্লোজার যতক্ষণ জীবিত থাকে (last use পর্যন্ত, NLL অনুযায়ী), captured
//    `&mut` ভেরিয়েবলটি বাইরে থেকে পড়া যায় না!
