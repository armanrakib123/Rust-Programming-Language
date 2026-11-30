//! # 006: `RUST_BACKTRACE` Environment Variable (`RUST_BACKTRACE=1` vs `full`)
//!
//! ## CLI Commands:
//! ```powershell
//! # সংক্ষিপ্ত backtrace (সবচেয়ে দরকারি ফ্রেমগুলো):
//! $env:RUST_BACKTRACE=1; cargo run
//!
//! # সম্পূর্ণ backtrace (inline frames, stdlib frames ও source lines-সহ):
//! $env:RUST_BACKTRACE="full"; cargo test
//! ```
//!
//! ## Core Concepts:
//! - `RUST_BACKTRACE=1` সেট করলে panic হওয়ার সাথে সাথে stderr-এ function call hierarchy প্রিন্ট হয়।
//! - Production error telemetry-তে `std::panic::set_hook` দিয়ে crash report log করে graceful alert পাঠানো হয়।

use std::panic;

fn main() {
    // Custom panic hook সেট করা (Observability / Sentry / Logging integration-এর মতো)
    panic::set_hook(Box::new(|info| {
        let loc = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        println!("[Custom Panic Hook] Caught panic at {}: {}", loc, info);
    }));

    // catch_unwind দিয়ে FFI boundary বা worker thread panic সামলানো যায়
    let res = panic::catch_unwind(|| {
        let v = [1, 2, 3];
        v[0] // safe access
    });
    println!("Unwind safe result: {:?}", res);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_catch_unwind_handles_panic() {
        let r = panic::catch_unwind(|| {
            if true {
                panic!("simulated worker panic");
            }
        });
        assert!(r.is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. সতর্কতা: `panic::catch_unwind` সাধারণ error handling-এর জন্য নয় (`Result` ব্যবহার করুন)!
//    এটি কেবল thread pool, web framework request boundary, বা C FFI boundary-র জন্য।
// 2. `Cargo.toml`-এ `panic = "abort"` সেট করা থাকলে `catch_unwind` কাজ করবে না!
