//! # Topic: Multiple Immutable References (একাধিক ইমিউটেবল রেফারেন্স — `&T`)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Read-heavy workloads (যেমন Configuration, Lookup Tables, Graph adjacency lists,
//!   বা Shared Cache)-এ একাধিক ফাংশন বা থ্রেড কোনো lock বা copy ছাড়াই একই ডেটা
//!   সমান্তরালে পড়তে পারে।
//! - যতগুলো ইচ্ছা `&T` একসাথে থাকতে পারে, কারণ কেউ ডেটা পরিবর্তন করতে পারছে না —
//!   ফলে কোনো Race Condition বা inconsistency হওয়ার সুযোগ নেই।
//!
//! ## Core Concepts:
//! - Shared aliasing is safe when read-only (`&T`).
//! - Read-only window / Multiple views into the same underlying buffer।
//! - "Frozen" state: যতক্ষণ `&T` জীবিত থাকে, owner নিজেও ডেটা mutate করতে বা move করতে পারে না।

#[derive(Debug)]
pub struct Config {
    pub service_name: String,
    pub max_connections: u32,
    pub timeout_ms: u64,
}

/// একই `Config`-এর একাধিক immutable reference একসাথে দুইটি ফাংশনে ব্যবহার করা হচ্ছে।
pub fn validate_config(cfg_a: &Config, cfg_b: &Config) -> bool {
    cfg_a.max_connections > 0 && cfg_b.timeout_ms >= 100
}

/// একটি slice-এর ওপর একাধিক read-only view তৈরি করে তুলনা করে (zero copy)।
pub fn count_matching_prefix_suffix(data: &[i32], k: usize) -> usize {
    if k > data.len() {
        return 0;
    }
    // একই `data` slice থেকে দুটো overlapping বা disjoint immutable view!
    let prefix: &[i32] = &data[..k];
    let suffix: &[i32] = &data[data.len() - k..];

    prefix
        .iter()
        .zip(suffix.iter())
        .filter(|(a, b)| a == b)
        .count()
}

fn main() {
    let mut cfg = Config {
        service_name: String::from("auth-gateway"),
        max_connections: 500,
        timeout_ms: 250,
    };

    // একাধিক immutable reference একসাথে তৈরি ও ব্যবহার
    let r1 = &cfg;
    let r2 = &cfg;
    let r3 = &cfg.service_name;

    println!("r1: {}, r2.max: {}, r3: {}", r1.service_name, r2.max_connections, r3);
    println!("Valid config?: {}", validate_config(r1, r2));

    // এখানে r1, r2, r3 আর ব্যবহৃত হচ্ছে না (NLL), তাই এখন `cfg` আবার mutable!
    cfg.max_connections = 1000;
    println!("Updated max_connections: {}", cfg.max_connections);

    let arr = [10, 20, 30, 10, 20];
    println!("Matching prefix/suffix (k=2): {}", count_matching_prefix_suffix(&arr, 2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multiple_immutable_views() {
        let arr = [1, 2, 9, 1, 2];
        assert_eq!(count_matching_prefix_suffix(&arr, 2), 2);
        assert_eq!(count_matching_prefix_suffix(&arr, 10), 0);
    }

    #[test]
    fn test_validate_same_config_twice() {
        let cfg = Config {
            service_name: "api".into(),
            max_connections: 10,
            timeout_ms: 200,
        };
        assert!(validate_config(&cfg, &cfg));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Owner Frozen During Borrow: কোনো ভেরিয়েবল যখন immutably borrowed থাকে, তখন মূল
//    owner-ও (যদিও `let mut` হয়) ওই ডেটা পরিবর্তন করতে বা ফাংশনে move করতে পারে না
//    যতক্ষণ না borrow-টির last use শেষ হয়।
// 2. Interior Mutability Exception: `Cell<T>`, `RefCell<T>`, `Mutex<T>`, `AtomicUsize`
//    থাকলে `&T` দিয়েও ভেতরের মান নিরাপদভাবে পরিবর্তন করা যায় (যথাক্রমে single-thread
//    runtime borrow check ও atomic/lock synchronization-এর মাধ্যমে)।
