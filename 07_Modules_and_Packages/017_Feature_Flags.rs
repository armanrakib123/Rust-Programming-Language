//! # 017: Feature Flags (`[features]`, `#[cfg(feature = "...")]`, Additive Rule)
//!
//! এই ফাইলে Cargo **Feature Flags** কীভাবে compile-time conditional compilation দেয়, optional dependencies
//! যুক্ত করে এবং কেন Cargo features অবশ্যই **Additive** হতে হয় তা ব্যাখ্যা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - `serde`, `tokio`, `reqwest`, `sqlx`-এর মতো প্রতিটি বড় Rust crate ব্যবহারকারীকে শুধু প্রয়োজনীয়
//!   অংশ compile করার সুযোগ দেয় (যেমন `tokio = { features = ["rt", "net"] }` vs `"full"`), যা
//!   compile time ও binary size কমায় এবং `no_std` / embedded environment সাপোর্ট করে!
//!
//! ## `Cargo.toml` Feature Configuration Example:
//! ```toml
//! [features]
//! # বাই ডিফল্ট `cargo build` করলে এই feature-গুলো চালু থাকবে
//! default = ["json"]
//!
//! # Custom features
//! json = ["dep:serde_json"]
//! metrics = []
//! full = ["json", "metrics"]
//!
//! [dependencies]
//! serde_json = { version = "1.0", optional = true }
//! ```
//!
//! ## CLI Usage:
//! - `cargo build --no-default-features`
//! - `cargo build --no-default-features --features metrics`
//! - `cargo test --all-features`

/// `#[cfg(feature = "...")]` ব্যবহারের প্যাটার্ন (এই standalone ফাইলে `#[cfg(not(test))]` / `cfg!` দিয়ে
/// compile-time conditional compilation দেখানো হয়েছে)
pub mod telemetry_client {
    /// Compile-time feature flag check (`cfg!` macro compile-time boolean দেয়)
    pub fn build_capabilities() -> Vec<&'static str> {
        let mut caps = vec!["core-http"];

        // বাস্তব Cargo crate-এ এখানে থাকবে: `if cfg!(feature = "json")`
        if cfg!(target_pointer_width = "64") {
            caps.push("64bit-fast-counters");
        }
        if cfg!(debug_assertions) {
            caps.push("debug-diagnostics");
        }
        caps
    }

    /// `#[cfg(...)]` দিয়ে function-এর সম্পূর্ণ implementation compile-time-এ বদলানো যায় (Zero runtime cost!)
    #[cfg(debug_assertions)]
    pub fn emit_trace(msg: &str) -> String {
        format!("[DEV-TRACE] {}", msg)
    }

    #[cfg(not(debug_assertions))]
    pub fn emit_trace(_msg: &str) -> String {
        // Release build-এ কোনো formatting overhead নেই!
        String::new()
    }
}

fn main() {
    println!("Compiled capabilities: {:?}", telemetry_client::build_capabilities());
    println!("Trace output: '{}'", telemetry_client::emit_trace("Query took 2ms"));

    // Cargo Feature Unification Rule (খুবই গুরুত্বপূর্ণ!):
    println!("\nGolden Rule of Cargo Features:");
    println!("  Features MUST be ADDITIVE! কখনো mutually exclusive feature বানাবেন না");
    println!("  (যেমন `use_async` vs `use_sync` একসাথে চালু হলে compile ভেঙে যাওয়া উচিত নয়)।");
}

#[cfg(test)]
mod tests {
    use super::telemetry_client::*;

    #[test]
    fn test_capabilities_always_include_core() {
        let caps = build_capabilities();
        assert!(caps.contains(&"core-http"));
    }

    #[test]
    fn test_emit_trace_compiles_cleanly() {
        let out = emit_trace("ping");
        if cfg!(debug_assertions) {
            assert_eq!(out, "[DEV-TRACE] ping");
        } else {
            assert_eq!(out, "");
        }
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Interview Question: Cargo features কেন **additive** হতে হয়?
//    উত্তর: একটি dependency graph-এ Crate A যদি `foo` crate-এর `feature1` চায় এবং Crate B যদি `foo`-এর
//    `feature2` চায়, তবে Cargo দুটোকে merge (union) করে `feature1 + feature2` একসাথে compile করে!
//    তাই `#[cfg(not(feature = "..."))]` দিয়ে কিছু disable করলে অন্য crate-এর build ভেঙে যায়!
// 2. `optional = true` dependency লিখলে আগে স্বয়ংক্রিয়ভাবে একই নামের feature তৈরি হতো;
//    আধুনিক Rust-এ `dep:crate_name` syntax ব্যবহার করুন যাতে অপ্রয়োজনীয় public feature তৈরি না হয়।
// 3. CI-তে অবশ্যই `cargo hack check --feature-powerset` বা অন্তত `--no-default-features` এবং
//    `--all-features` উভয়ই টেস্ট করুন!
