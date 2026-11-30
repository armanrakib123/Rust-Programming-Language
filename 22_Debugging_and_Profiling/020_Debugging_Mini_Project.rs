//! # 020: Debugging & Profiling Mini Project — Lightweight In-Process Latency & Hotspot Profiler
//!
//! ## প্রজেক্টের উদ্দেশ্য:
//! RAII Scope Guard (`Drop` trait) + Thread-safe `Mutex<HashMap>` ব্যবহার করে একটি **Zero-Dependency
//! Function Profiler** তৈরি করা, যা প্রতিটি named scope-এর call count, total time, max time,
//! এবং average time প্রিন্ট করে (ঠিক mini Tracy / Flamegraph collector-এর মতো)!

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Debug, Default, Clone)]
pub struct SpanStats {
    pub calls: u64,
    pub total: Duration,
    pub max: Duration,
}

#[derive(Clone, Default)]
pub struct MiniProfiler {
    stats: Arc<Mutex<HashMap<&'static str, SpanStats>>>,
}

impl MiniProfiler {
    pub fn scope(&self, name: &'static str) -> ProfileGuard<'_> {
        ProfileGuard {
            name,
            start: Instant::now(),
            profiler: self,
        }
    }

    pub fn record(&self, name: &'static str, elapsed: Duration) {
        let mut map = self.stats.lock().unwrap();
        let entry = map.entry(name).or_default();
        entry.calls += 1;
        entry.total += elapsed;
        if elapsed > entry.max {
            entry.max = elapsed;
        }
    }

    pub fn report(&self) -> Vec<(&'static str, SpanStats)> {
        let map = self.stats.lock().unwrap();
        let mut rows: Vec<_> = map.iter().map(|(&k, v)| (k, v.clone())).collect();
        rows.sort_by(|a, b| b.1.total.cmp(&a.1.total)); // সবচেয়ে ধীর hotspot সবার আগে!
        rows
    }
}

pub struct ProfileGuard<'a> {
    name: &'static str,
    start: Instant,
    profiler: &'a MiniProfiler,
}

impl Drop for ProfileGuard<'_> {
    fn drop(&mut self) {
        self.profiler.record(self.name, self.start.elapsed());
    }
}

fn main() {
    let prof = MiniProfiler::default();
    for _ in 0..5 {
        let _g1 = prof.scope("parse_payload");
        let _sum: u64 = (0..10_000).sum();
        drop(_g1);

        let _g2 = prof.scope("db_write_sim");
        std::thread::sleep(Duration::from_millis(2));
    }

    println!("=== Mini Profiler Report (Hotspots First) ===");
    for (name, st) in prof.report() {
        println!("{:<16} | calls={} | total={:?} | max={:?}", name, st.calls, st.total, st.max);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mini_profiler_raii_span() {
        let prof = MiniProfiler::default();
        {
            let _g = prof.scope("step_a");
            std::thread::sleep(Duration::from_millis(1));
        }
        let rep = prof.report();
        assert_eq!(rep.len(), 1);
        assert_eq!(rep[0].0, "step_a");
        assert_eq!(rep[0].1.calls, 1);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. RAII `Drop` guard-এর সৌন্দর্য: ফাংশন মাঝপথে `return` করুক, `?` দিয়ে error দিক, বা panic
//    করুক — `ProfileGuard::drop` সবসময়ই চলবে এবং সময় রেকর্ড করবে!
