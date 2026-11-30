//! # 002: The `mod` Keyword (Inline Modules, File Resolution & `#[path]`)
//!
//! এই ফাইলে `mod` keyword কীভাবে inline module এবং external file module লোড করে তা ব্যাখ্যা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - বড় প্রোজেক্টে কোড ভাগ করার জন্য কখন `mod name { ... }` (inline) এবং কখন `mod name;` (file-based)
//!   ব্যবহার করতে হয় তা জানা জরুরি।
//!
//! ## Compiler File Resolution Rules (যখন আপনি `mod foo;` লেখেন):
//! 1. যদি `crate` root (`src/lib.rs` বা `src/main.rs`)-এ `mod foo;` থাকে, compiler খোঁজে:
//!    - `src/foo.rs` (আধুনিক Rust 2018/2021 স্টাইল — Recommended)
//!    - অথবা `src/foo/mod.rs` (পুরনো স্টাইল)
//! 2. যদি `src/foo.rs`-এর ভেতর `mod bar;` থাকে, compiler খোঁজে:
//!    - `src/foo/bar.rs` (Recommended)
//!    - অথবা `src/foo/bar/mod.rs`

/// Inline module-এর মাধ্যমে namespace আলাদা করা
mod telemetry {
    pub mod metrics {
        pub fn record_latency_ms(endpoint: &str, ms: u64) -> String {
            format!("metric:endpoint={},latency_ms={}", endpoint, ms)
        }
    }

    pub mod tracing {
        pub fn start_span(name: &str) -> String {
            format!("span:started={}", name)
        }
    }
}

/// Conditional compilation-এর সাথে `mod` ব্যবহার (যেমন OS-specific বা test-only module)
#[cfg(target_os = "windows")]
mod platform_info {
    pub fn os_label() -> &'static str {
        "Windows"
    }
}

#[cfg(not(target_os = "windows"))]
mod platform_info {
    pub fn os_label() -> &'static str {
        "Unix-like"
    }
}

fn main() {
    let m = telemetry::metrics::record_latency_ms("/v1/search", 14);
    let s = telemetry::tracing::start_span("db_query");
    println!("{} | {}", m, s);
    println!("Detected Platform: {}", platform_info::os_label());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inline_modules() {
        assert_eq!(
            telemetry::metrics::record_latency_ms("/ping", 2),
            "metric:endpoint=/ping,latency_ms=2"
        );
        assert_eq!(telemetry::tracing::start_span("auth"), "span:started=auth");
    }

    #[test]
    fn test_platform_module_exists() {
        assert!(!platform_info::os_label().is_empty());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Pitfall: একইসাথে `src/foo.rs` এবং `src/foo/mod.rs` দুটিই থাকলে compiler `E0761` (ambiguous module file) error দেয়!
// 2. আধুনিক Rust (2018+ Edition)-এ `mod.rs` এড়িয়ে `foo.rs` + `foo/bar.rs` স্টাইল ব্যবহার করা ভালো;
//    এতে IDE-তে ২০টি ট্যাবের নাম একসাথে `mod.rs` দেখায় না!
// 3. `#[cfg(...)] mod ...` দিয়ে OS-specific code আলাদা করলে runtime branching ছাড়াই clean abstraction পাওয়া যায়।
