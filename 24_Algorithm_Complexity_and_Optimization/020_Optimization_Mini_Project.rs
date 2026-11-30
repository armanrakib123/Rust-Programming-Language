//! # 020: Optimization Mini Project — High-Throughput Zero-Copy Log Aggregator
//!
//! ## প্রজেক্টের উদ্দেশ্য:
//! Cache Locality, Zero-Copy `&str` slicing, Single-pass `HashMap` aggregation, এবং
//! Pre-allocated output buffer ব্যবহার করে একটি fast Log Analytics Engine তৈরি করা।

use std::collections::HashMap;

#[derive(Debug, Default, PartialEq)]
pub struct EndpointStats {
    pub count: u64,
    pub total_latency_us: u64,
    pub errors: u64,
}

/// Zero-copy `&'a str` key ব্যবহার করে প্রতি লাইন আলাদা String allocate না করেই aggregate করে!
pub fn aggregate_logs<'a>(log_blob: &'a str) -> HashMap<&'a str, EndpointStats> {
    let mut stats: HashMap<&'a str, EndpointStats> = HashMap::with_capacity(64);

    for line in log_blob.lines() {
        let mut parts = line.split_ascii_whitespace();
        let Some(endpoint) = parts.next() else { continue };
        let Some(status_str) = parts.next() else { continue };
        let Some(lat_str) = parts.next() else { continue };

        let Ok(status) = status_str.parse::<u16>() else { continue };
        let Ok(lat_us) = lat_str.parse::<u64>() else { continue };

        let entry = stats.entry(endpoint).or_default();
        entry.count += 1;
        entry.total_latency_us += lat_us;
        if status >= 500 {
            entry.errors += 1;
        }
    }
    stats
}

fn main() {
    let logs = "\
/api/login 200 1200
/api/orders 500 45000
/api/login 200 800
/api/orders 200 3000";

    let summary = aggregate_logs(logs);
    for (ep, st) in &summary {
        println!(
            "{:<15} | reqs={} | avg_us={} | errors={}",
            ep,
            st.count,
            st.total_latency_us / st.count,
            st.errors
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero_copy_log_aggregator() {
        let logs = "/health 200 100\n/pay 502 5000\n/pay 200 1000\n";
        let res = aggregate_logs(logs);
        assert_eq!(res["/health"], EndpointStats { count: 1, total_latency_us: 100, errors: 0 });
        assert_eq!(res["/pay"], EndpointStats { count: 2, total_latency_us: 6000, errors: 1 });
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `split_ascii_whitespace()` সাধারণ `split_whitespace()`-এর চেয়ে দ্রুত কারণ এটি
//    Unicode whitespace lookup table স্কিপ করে!
