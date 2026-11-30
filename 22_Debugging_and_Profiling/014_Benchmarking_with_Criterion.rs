//! # 014: Benchmarking with Criterion (`criterion` crate)
//!
//! ## Cargo.toml Setup:
//! ```toml
//! [dev-dependencies]
//! criterion = { version = "0.5", features = ["html_reports"] }
//!
//! [[bench]]
//! name = "my_benchmark"
//! harness = false
//! ```
//!
//! ## Real `benches/my_benchmark.rs` Example:
//! ```ignore
//! use criterion::{black_box, criterion_group, criterion_main, Criterion};
//!
//! fn fibonacci_iter(n: u64) -> u64 {
//!     let (mut a, mut b) = (0, 1);
//!     for _ in 0..n { (a, b) = (b, a + b); }
//!     a
//! }
//!
//! fn criterion_benchmark(c: &mut Criterion) {
//!     c.bench_function("fib 20", |b| b.iter(|| fibonacci_iter(black_box(20))));
//! }
//!
//! criterion_group!(benches, criterion_benchmark);
//! criterion_main!(benches);
//! ```

/// `std::time::Instant` + `black_box` দিয়ে একটি সরল deterministic benchmark helper।
pub fn fibonacci_iter(n: u64) -> u64 {
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 0..n {
        let next = a + b;
        a = b;
        b = next;
    }
    a
}

fn main() {
    let start = std::time::Instant::now();
    let mut sink = 0u64;
    for _ in 0..10_000 {
        sink ^= std::hint::black_box(fibonacci_iter(std::hint::black_box(30)));
    }
    println!("10k runs took {:?} (sink={})", start.elapsed(), sink);
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Criterion কেবল average time নয়, বরং **outlier detection**, **p-value statistical regression
//    comparison**, এবং সুন্দর HTML violin plots তৈরি করে!
