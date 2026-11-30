//! # 019: Performance Regression Analysis (P95/P99 Latency ও CI Benchmark Gates)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - গড় (Average/Mean) latency দেখে পারফরম্যান্স বোঝা যায় না! ১০টি request-এর ৯টি 1ms হলে
//!   এবং ১টি 1000ms হলে mean ~100ms, কিন্তু **p99 = 1000ms** (যেটা আসল user experience নষ্ট করে)।
//! - CI-তে `critcmp` বা custom percentile gate বসিয়ে PR merge-এর আগেই regression ধরা হয়।

pub fn percentile(sorted_samples: &[u64], p: f64) -> u64 {
    assert!(!sorted_samples.is_empty());
    let idx = ((p / 100.0) * (sorted_samples.len() - 1) as f64).round() as usize;
    sorted_samples[idx.min(sorted_samples.len() - 1)]
}

pub fn check_regression(baseline_p99_us: u64, current_p99_us: u64, max_allowed_pct: f64) -> Result<(), String> {
    let diff_pct = ((current_p99_us as f64 - baseline_p99_us as f64) / baseline_p99_us as f64) * 100.0;
    if diff_pct > max_allowed_pct {
        Err(format!("REGRESSION: p99 regressed by {:.2}% ({}us -> {}us)", diff_pct, baseline_p99_us, current_p99_us))
    } else {
        Ok(())
    }
}

fn main() {
    let mut latencies = vec![100, 110, 105, 120, 115, 130, 140, 125, 118, 950];
    latencies.sort_unstable();
    let p50 = percentile(&latencies, 50.0);
    let p99 = percentile(&latencies, 99.0);
    println!("p50 = {}us, p99 = {}us", p50, p99);
    println!("Regression check (baseline 900us, max 10%): {:?}", check_regression(900, p99, 10.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_percentile_and_regression_gate() {
        let samples = [10, 20, 30, 40, 100];
        assert_eq!(percentile(&samples, 50.0), 30);
        assert!(check_regression(100, 120, 10.0).is_err());
        assert!(check_regression(100, 105, 10.0).is_ok());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Coordinated Omission: লোড টেস্টে request timeout হলে তা গুনতে ভুললে p99 ভুয়া কম দেখায়;
//    সবসময় `hdrhistogram` বা `wrk2`-এর মতো coordinated-omission-aware টুল ব্যবহার করুন!
