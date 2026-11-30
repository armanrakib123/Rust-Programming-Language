//! # `FromIterator` Trait ও `.collect()`-এর জাদু (`std::iter::FromIterator`)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এর `.collect::<Collection>()` প্যাটার্নটি `FromIterator` trait-এর উপর দাঁড়িয়ে আছে।
//! - শুধু `Vec` বা `HashMap` নয়—আপনি `Result<Vec<T>, E>` বা `Option<Vec<T>>`-এও collect
//!   করতে পারেন! যদি stream-এ কোনো একটি element `Err` হয়, তবে `collect()` সাথে সাথে
//!   short-circuit করে প্রথম `Err` রিটার্ন করে!
//!
//! Core Concepts:
//! - `fn from_iter<T: IntoIterator<Item = A>>(iter: T) -> Self;`
//! - `Iterator::collect<B: FromIterator<Self::Item>>(self) -> B`
//! - Custom aggregation struct-এ `FromIterator` implement করলে data pipeline অত্যন্ত পরিচ্ছন্ন হয়।
//!
//! Time & Space Complexity:
//! - `O(N)` single-pass aggregation; `size_hint()` ব্যবহার করলে pre-allocation সম্ভব।

use std::iter::FromIterator;

/// একটি Streaming Metrics Summary যা raw latency samples থেকে single-pass-এ তৈরি হয়।
#[derive(Debug, PartialEq)]
pub struct LatencyStats {
    pub count: usize,
    pub total_ms: u64,
    pub min_ms: u64,
    pub max_ms: u64,
}

impl LatencyStats {
    pub fn average_ms(&self) -> f64 {
        if self.count == 0 {
            0.0
        } else {
            self.total_ms as f64 / self.count as f64
        }
    }
}

/// `FromIterator<u64>` implement করায় যেকোনো `u64` iterator সরাসরি `.collect::<LatencyStats>()`
/// করতে পারবে!
impl FromIterator<u64> for LatencyStats {
    fn from_iter<I: IntoIterator<Item = u64>>(iter: I) -> Self {
        let mut count = 0usize;
        let mut total_ms = 0u64;
        let mut min_ms = u64::MAX;
        let mut max_ms = 0u64;

        for sample in iter {
            count += 1;
            total_ms = total_ms.saturating_add(sample);
            if sample < min_ms {
                min_ms = sample;
            }
            if sample > max_ms {
                max_ms = sample;
            }
        }

        if count == 0 {
            min_ms = 0; // Empty input edge case-এ u64::MAX না রেখে 0 রাখা হয়েছে
        }

        Self {
            count,
            total_ms,
            min_ms,
            max_ms,
        }
    }
}

/// String list থেকে integer parse করে `Result<Vec<u64>, _>` হিসেবে collect করার উদাহরণ
pub fn parse_all_latencies(raw: &[&str]) -> Result<Vec<u64>, std::num::ParseIntError> {
    // এখানে `Result<Vec<u64>, E>`-এর built-in `FromIterator<Result<u64, E>>` ব্যবহৃত হচ্ছে!
    raw.iter().map(|s| s.trim().parse::<u64>()).collect()
}

fn main() {
    let raw_logs = ["12", "45", "8", "105", "30"];
    match parse_all_latencies(&raw_logs) {
        Ok(latencies) => {
            // Custom `FromIterator` ব্যবহার করে single-pass statistics তৈরি
            let stats: LatencyStats = latencies.into_iter().collect();
            println!("{:?} | avg = {:.2} ms", stats, stats.average_ms());
        }
        Err(e) => println!("Parse error: {}", e),
    }

    // Fail-fast short-circuit demo
    let bad_logs = ["10", "invalid_num", "20"];
    println!("Bad logs parse result: {:?}", parse_all_latencies(&bad_logs));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_custom_from_iterator_normal_and_empty() {
        let stats: LatencyStats = vec![10, 50, 30].into_iter().collect();
        assert_eq!(
            stats,
            LatencyStats {
                count: 3,
                total_ms: 90,
                min_ms: 10,
                max_ms: 50
            }
        );

        let empty: LatencyStats = std::iter::empty().collect();
        assert_eq!(empty.count, 0);
        assert_eq!(empty.min_ms, 0);
        assert_eq!(empty.average_ms(), 0.0);
    }

    #[test]
    fn test_collect_into_result_short_circuits() {
        assert_eq!(parse_all_latencies(&["1", "2", "3"]), Ok(vec![1, 2, 3]));
        assert!(parse_all_latencies(&["1", "bad", "3"]).is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Turbofish (`::<Type>`): যখন compiler return type infer করতে পারে না, তখন
//    `.collect::<Vec<_>>()` বা `let v: Vec<_> = iter.collect();` লিখতে হয়।
// 2. `FromIterator<Result<T, E>>` for `Result<C, E>`: এটি প্রথম `Err`-এ iteration থামিয়ে দেয়,
//    ফলে অপ্রয়োজনীয় কাজ হয় না (Short-circuiting)।
