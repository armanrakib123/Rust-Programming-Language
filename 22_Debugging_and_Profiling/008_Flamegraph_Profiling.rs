//! # 008: Flamegraph Profiling (`cargo-flamegraph`)
//!
//! ## CLI Commands (`cargo-flamegraph`):
//! ```bash
//! cargo install flamegraph
//!
//! # Cargo.toml-এ অবশ্যই যোগ করুন:
//! # [profile.release]
//! # debug = true
//!
//! cargo flamegraph --bin my_server          # Linux-এ perf, macOS-এ DTrace, Windows-এ DTrace/blondie ব্যবহার করে
//! # আউটপুট হিসেবে `flamegraph.svg` তৈরি হয় যা ব্রাউজারে খোলা যায়!
//! ```
//!
//! ## Flamegraph পড়ার নিয়ম:
//! - **X-axis**: Alphabetical sort (সময়ের ক্রম নয়!) — যে বার যত চওড়া, সেই ফাংশনে CPU তত বেশি সময় ব্যয় করেছে।
//! - **Y-axis**: Call stack depth (নিচে `main`, ওপরে leaf function)।
//! - **চওড়া চ্যাপ্টা মাথা (Wide plateaus)** = আপনার মূল Optimization Target!

pub fn simulate_work_hot_path(n: u64) -> u64 {
    (0..n).fold(0u64, |acc, x| acc.wrapping_add(x.wrapping_mul(31)))
}

fn main() {
    let out = std::hint::black_box(simulate_work_hot_path(100_000));
    println!("Hot path result: {}", out);
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Flamegraph-এ যদি সব সময় `malloc`/`free` বা `memcpy`-তে দেখা যায়, তবে আপনি প্রচুর
//    অপ্রয়োজনীয় `.clone()` বা ছোট `String`/`Vec` allocation করছেন!
