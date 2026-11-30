//! # 018: Struct and Enum Composition (কম্পোজিশন ওভার ইনহেরিট্যান্স)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! Rust-এ OOP-এর মতো Class Inheritance (`class Dog extends Animal`) নেই—এবং এটি একটি ইচ্ছাকৃত
//! ডিজাইন সিদ্ধান্ত! বড় কোডবেসে deep inheritance hierarchy "Fragile Base Class" সমস্যা তৈরি করে।
//! এর বদলে Rust **Composition (Struct + Enum + Trait)** ব্যবহার করে, যা অনেক বেশি modular,
//! testable ও cache-friendly।
//!
//! ## Core Concepts:
//! - **Shared Fields in Outer Struct + Varying Behavior in Inner Enum**:
//!   সব variant-এ কমন field (`id`, `created_at`) থাকলে সেগুলো বাইরের `struct`-এ রাখুন এবং
//!   পরিবর্তনশীল অংশ ভেতরের `enum`-এ রাখুন! এতে প্রতিটি enum variant-এ একই field duplicate করতে হয় না।
//! - **Trait Composition**: ছোট ছোট capability trait + composed structs।

#[derive(Debug, Clone, PartialEq)]
struct Metadata {
    event_id: u64,
    timestamp_sec: u64,
    service: String,
}

#[derive(Debug, Clone, PartialEq)]
enum EventKind {
    UserSignup { user_id: u64, plan: String },
    ApiLatencySpike { endpoint: String, p99_ms: u32 },
    CacheEviction { evicted_keys: usize },
}

/// Composition Pattern: Common header (`Metadata`) + Polymorphic payload (`EventKind`)।
/// ফলে প্রতিবার `event.meta.event_id` পড়তে কোনো `match` করতে হয় না!
#[derive(Debug, Clone, PartialEq)]
struct TelemetryEnvelope {
    meta: Metadata,
    kind: EventKind,
}

impl TelemetryEnvelope {
    fn new(event_id: u64, timestamp_sec: u64, service: &str, kind: EventKind) -> Self {
        Self {
            meta: Metadata {
                event_id,
                timestamp_sec,
                service: service.to_string(),
            },
            kind,
        }
    }

    fn severity(&self) -> &'static str {
        match &self.kind {
            EventKind::ApiLatencySpike { p99_ms, .. } if *p99_ms > 500 => "HIGH",
            EventKind::CacheEviction { evicted_keys } if *evicted_keys > 10_000 => "WARN",
            _ => "INFO",
        }
    }

    fn format_line(&self) -> String {
        format!(
            "[{}][ts={}][id={}][{}] {:?}",
            self.severity(),
            self.meta.timestamp_sec,
            self.meta.event_id,
            self.meta.service,
            self.kind
        )
    }
}

fn main() {
    println!("=== 018: Struct and Enum Composition ===");
    let events = vec![
        TelemetryEnvelope::new(
            1,
            17000010,
            "auth-svc",
            EventKind::UserSignup {
                user_id: 42,
                plan: "Pro".into(),
            },
        ),
        TelemetryEnvelope::new(
            2,
            17000015,
            "checkout-svc",
            EventKind::ApiLatencySpike {
                endpoint: "/pay".into(),
                p99_ms: 820,
            },
        ),
    ];

    for ev in &events {
        println!("{}", ev.format_line());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_composition_direct_common_access() {
        let e = TelemetryEnvelope::new(
            99,
            12345,
            "search",
            EventKind::CacheEviction { evicted_keys: 20_000 },
        );
        // Common field direct access without match
        assert_eq!(e.meta.event_id, 99);
        assert_eq!(e.severity(), "WARN");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. "Struct wrapping an Enum" (যেমন `struct Event { common: Header, kind: EventKind }`) হলো
//    Rust-এর একটি গোল্ড-স্ট্যান্ডার্ড ডিজাইন প্যাটার্ন। যদি `Header` ভেতরের প্রতিটি enum variant-এ
//    রাখতেন, তবে `event.id()` পড়ার জন্যও `match` লিখতে হতো!
// 2. Open vs Closed Polymorphism:
//    - যদি variant সংখ্যা নির্দিষ্ট (closed set) হয় তবে `enum` (static, fast, exhaustive)।
//    - যদি ভবিষ্যতে plugins/third-party নতুন type যোগ করবে (open set) তবে `Box<dyn Trait>`।
