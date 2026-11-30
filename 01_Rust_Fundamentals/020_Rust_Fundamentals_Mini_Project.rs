//! # 020: Rust Fundamentals Mini Project (বেসিক কনসেপ্টের সমন্বিত মিনি-প্রোজেক্ট)
//!
//! ## প্রোজেক্ট: Server Telemetry & SLA Analyzer (সার্ভার টেলিমেট্রি বিশ্লেষক)
//! আমরা `01_Rust_Fundamentals`-এর সবগুলো মৌলিক ধারণা—`const`, `static AtomicU64`,
//! `Shadowing`, `Scalar` ও `Compound` টাইপ (`Tuples`, `Arrays`, `Slices`), `Type Casting`
//! (`TryFrom`/`From`), `Expression-oriented` লজিক, এবং `Function Parameter` মোড—একত্র করে
//! একটি ক্লিন, প্রোডাকশন-স্টাইল মিনি-অ্যানালাইজার তৈরি করেছি।

use std::sync::atomic::{AtomicU64, Ordering};

/// Compile-time কনস্ট্যান্ট: SLA থ্রেশহোল্ড (মিলিসেকেন্ড)।
const SLA_THRESHOLD_MS: u32 = 200;
const MAX_BATCH_SAMPLES: usize = 64;

/// থ্রেড-সেফ গ্লোবাল অডিট কাউন্টার।
static ANALYZED_BATCHES: AtomicU64 = AtomicU64::new(0);

/// রেজাল্ট সামারি টাপল: `(min_ms, max_ms, avg_ms, sla_violations)`
type TelemetrySummary = (u32, u32, f64, usize);

/// কাঁচা স্ট্রিং স্লাইস থেকে ল্যাটেন্সি পার্স করে এবং নিরাপদ রেঞ্জে যাচাই করে (Shadowing + TryFrom)।
fn parse_latency_sample(raw: &str) -> Result<u32, &'static str> {
    let sample = raw.trim();
    if sample.is_empty() {
        return Err("Empty latency sample");
    }
    let sample: u64 = sample.parse().map_err(|_| "Non-numeric latency value")?;
    u32::try_from(sample).map_err(|_| "Latency sample overflows u32")
}

/// স্লাইস (`&[u32]`) ব্যবহার করে Zero-Copy উপায়ে মিনিমাম, ম্যাক্সিমাম, গড় ও SLA ভঙ্গ গণনা।
fn analyze_latencies(samples: &[u32]) -> Result<TelemetrySummary, &'static str> {
    if samples.is_empty() {
        return Err("Cannot analyze empty telemetry batch");
    }
    if samples.len() > MAX_BATCH_SAMPLES {
        return Err("Batch size exceeds MAX_BATCH_SAMPLES");
    }

    let mut min_ms = samples[0];
    let mut max_ms = samples[0];
    let mut sum_ms: u64 = 0;
    let mut violations: usize = 0;

    for &ms in samples {
        if ms < min_ms {
            min_ms = ms;
        }
        if ms > max_ms {
            max_ms = ms;
        }
        // `u64::from` (Lossless) দিয়ে যোগফলে ওভারফ্লো আটকানো হচ্ছে
        sum_ms = sum_ms.saturating_add(u64::from(ms));
        if ms > SLA_THRESHOLD_MS {
            violations += 1;
        }
    }

    let avg_ms = (sum_ms as f64) / (samples.len() as f64);
    ANALYZED_BATCHES.fetch_add(1, Ordering::Relaxed);

    Ok((min_ms, max_ms, avg_ms, violations))
}

/// স্ট্যাক-অ্যালোকেটেড ফিক্সড অ্যারেতে `[<50ms, 50-200ms, >200ms]` হিস্টোগ্রাম তৈরি করে।
fn latency_histogram(samples: &[u32]) -> [usize; 3] {
    let mut bins = [0usize; 3];
    for &ms in samples {
        let idx = if ms < 50 {
            0
        } else if ms <= SLA_THRESHOLD_MS {
            1
        } else {
            2
        };
        bins[idx] += 1;
    }
    bins
}

fn main() {
    let raw_inputs = [" 45", "120 ", "310", "18", "205"];
    let mut parsed = Vec::with_capacity(raw_inputs.len());

    for raw in raw_inputs {
        match parse_latency_sample(raw) {
            Ok(ms) => parsed.push(ms),
            Err(e) => eprintln!("Skipping invalid sample '{}': {}", raw, e),
        }
    }

    match analyze_latencies(&parsed) {
        Ok((min_ms, max_ms, avg_ms, violations)) => {
            println!(
                "Telemetry -> min={}ms, max={}ms, avg={:.2}ms, SLA_violations={}",
                min_ms, max_ms, avg_ms, violations
            );
            println!("Histogram [<50, 50..=200, >200]: {:?}", latency_histogram(&parsed));
            println!("Total batches analyzed: {}", ANALYZED_BATCHES.load(Ordering::Relaxed));
        }
        Err(e) => eprintln!("Analysis failed: {}", e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_latency_sample() {
        assert_eq!(parse_latency_sample(" 150 "), Ok(150));
        assert!(parse_latency_sample("").is_err());
        assert!(parse_latency_sample("-5").is_err());
        assert!(parse_latency_sample("99999999999").is_err());
    }

    #[test]
    fn test_analyze_latencies_and_histogram() {
        let data = [25, 100, 200, 350];
        let (min_v, max_v, avg, viol) = analyze_latencies(&data).unwrap();
        assert_eq!(min_v, 25);
        assert_eq!(max_v, 350);
        assert!((avg - 168.75).abs() < 1e-9);
        assert_eq!(viol, 1); // 200 <= 200 (OK), 350 > 200 (1 violation)

        assert_eq!(latency_histogram(&data), [1, 2, 1]);
    }

    #[test]
    fn test_empty_and_oversized_batches() {
        assert!(analyze_latencies(&[]).is_err());
        let oversized = [10_u32; MAX_BATCH_SAMPLES + 1];
        assert!(analyze_latencies(&oversized).is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Clean Decomposition: ইনপুট পার্সিং (`parse_latency_sample`), কোর লজিক (`analyze_latencies`),
//    এবং I/O (`main`) আলাদা রাখলে প্রতিটি অংশ স্বাধীনভাবে unit test করা যায়।
// 2. Overflow & Boundary Hygiene: `sum_ms` হিসাবের সময় ইনপুট `u32` হলেও যোগফল `u64`-এ নেওয়া
//    হয়েছে যাতে বড় ব্যাচে যোগফল ওভারফ্লো না করে; এবং `<= SLA_THRESHOLD_MS` বাউন্ডারি টেস্ট করা হয়েছে।
// 3. Zero-Copy Slices: `analyze_latencies(&[u32])` এবং `latency_histogram(&[u32])` কোনো
//    মেমোরি অ্যালোকেশন ছাড়াই `Vec` বা Array উভয়ের ওপর চলে।
