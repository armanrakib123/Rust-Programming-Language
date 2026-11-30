//! # 020: Concurrency Mini-Project — Concurrent In-Memory Map-Reduce & Log Analyzer
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! একটি real-world concurrent system-এ একা শুধু `Mutex`, শুধু `Channel`, বা শুধু `Atomic` ব্যবহৃত হয় না —
//! বরং সবগুলোর সমন্বয় ঘটে! এই মিনি-প্রজেক্টে আমরা একটি **Concurrent Log Analytics Engine** তৈরি করছি
//! যা ব্যবহার করে:
//! 1. **Bounded `sync_channel`**: Backpressure-সহ log lines ingest করতে।
//! 2. **Worker Pool (`Arc<Mutex<Receiver>>`)**: Parallel parsing ও error categorization-এর জন্য।
//! 3. **`RwLock<HashMap>` + `AtomicU64`**: Concurrent stats aggregation এবং lock-free throughput metrics।
//! 4. **Graceful Shutdown**: সব log process না হওয়া পর্যন্ত clean termination।

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, SyncSender};
use std::sync::{Arc, Mutex, RwLock};
use std::thread;

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
enum LogLevel {
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone)]
struct LogReport {
    total_processed: u64,
    by_level: HashMap<LogLevel, u64>,
    top_errors: HashMap<String, u64>,
}

/// Concurrent Log Analyzer Service।
struct LogAnalyzer {
    sender: Option<SyncSender<String>>,
    workers: Vec<thread::JoinHandle<()>>,
    processed_count: Arc<AtomicU64>,
    level_counts: Arc<RwLock<HashMap<LogLevel, u64>>>,
    error_messages: Arc<Mutex<HashMap<String, u64>>>,
}

impl LogAnalyzer {
    fn new(num_workers: usize, queue_capacity: usize) -> Self {
        let (tx, rx) = mpsc::sync_channel::<String>(queue_capacity);
        let rx = Arc::new(Mutex::new(rx));
        let processed_count = Arc::new(AtomicU64::new(0));
        let level_counts = Arc::new(RwLock::new(HashMap::new()));
        let error_messages = Arc::new(Mutex::new(HashMap::new()));

        let mut workers = Vec::with_capacity(num_workers);
        for _ in 0..num_workers {
            let rx_c = Arc::clone(&rx);
            let proc_c = Arc::clone(&processed_count);
            let lvl_c = Arc::clone(&level_counts);
            let err_c = Arc::clone(&error_messages);

            workers.push(thread::spawn(move || loop {
                let line = {
                    let guard = rx_c.lock().unwrap();
                    guard.recv()
                };
                match line {
                    Ok(log_line) => {
                        Self::process_line(&log_line, &proc_c, &lvl_c, &err_c);
                    }
                    Err(_) => break, // Channel বন্ধ হয়েছে -> shutdown
                }
            }));
        }

        Self {
            sender: Some(tx),
            workers,
            processed_count,
            level_counts,
            error_messages,
        }
    }

    fn process_line(
        line: &str,
        processed_count: &AtomicU64,
        level_counts: &RwLock<HashMap<LogLevel, u64>>,
        error_messages: &Mutex<HashMap<String, u64>>,
    ) {
        let (level, msg) = if let Some(rest) = line.strip_prefix("ERROR:") {
            (LogLevel::Error, rest.trim())
        } else if let Some(rest) = line.strip_prefix("WARN:") {
            (LogLevel::Warn, rest.trim())
        } else {
            (LogLevel::Info, line.trim())
        };

        // Level count update
        {
            let mut map = level_counts.write().unwrap();
            *map.entry(level.clone()).or_insert(0) += 1;
        }

        // শুধু Error হলে error message frequency ট্র্যাক করি
        if level == LogLevel::Error {
            let mut errs = error_messages.lock().unwrap();
            *errs.entry(msg.to_string()).or_insert(0) += 1;
        }

        // Lock-free atomic increment
        processed_count.fetch_add(1, Ordering::Release);
    }

    /// Backpressure-সহ একটি log line submit করে।
    fn ingest(&self, line: impl Into<String>) {
        if let Some(ref tx) = self.sender {
            tx.send(line.into()).expect("Analyzer already shut down");
        }
    }

    /// চলমান অবস্থায় (non-destructive) লাইভ মেট্রিক্স রিপোর্ট দেখা যায়।
    fn live_processed_count(&self) -> u64 {
        self.processed_count.load(Ordering::Acquire)
    }

    /// সব pending log শেষ করে চূড়ান্ত রিপোর্ট তৈরি করে (Consumes `self`)।
    fn shutdown_and_report(mut self) -> LogReport {
        // Sender drop করে worker-দের EOF সংকেত দিচ্ছি
        drop(self.sender.take());
        for handle in self.workers.drain(..) {
            handle.join().unwrap();
        }

        LogReport {
            total_processed: self.processed_count.load(Ordering::Acquire),
            by_level: self.level_counts.read().unwrap().clone(),
            top_errors: self.error_messages.lock().unwrap().clone(),
        }
    }
}

fn main() {
    let analyzer = LogAnalyzer::new(3, 4);
    let sample_logs = vec![
        "INFO: Service booted on port 8080",
        "WARN: Cache miss rate 12%",
        "ERROR: DB connection timeout",
        "ERROR: DB connection timeout",
        "INFO: Health check OK",
        "ERROR: Redis ECONNREFUSED",
    ];

    for log in sample_logs {
        analyzer.ingest(log);
    }

    let report = analyzer.shutdown_and_report();
    println!("=== Concurrent Log Analytics Report ===");
    println!("Total Processed: {}", report.total_processed);
    println!("Counts by Level: {:?}", report.by_level);
    println!("Error Breakdown: {:?}", report.top_errors);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_analyzer_end_to_end() {
        let analyzer = LogAnalyzer::new(4, 8);
        for i in 0..40 {
            match i % 4 {
                0 => analyzer.ingest("ERROR: timeout"),
                1 => analyzer.ingest("WARN: high latency"),
                _ => analyzer.ingest("INFO: request ok"),
            }
        }
        let report = analyzer.shutdown_and_report();
        assert_eq!(report.total_processed, 40);
        assert_eq!(report.by_level.get(&LogLevel::Error), Some(&10));
        assert_eq!(report.by_level.get(&LogLevel::Warn), Some(&10));
        assert_eq!(report.by_level.get(&LogLevel::Info), Some(&20));
        assert_eq!(report.top_errors.get("timeout"), Some(&10));
    }

    #[test]
    fn test_live_count_method() {
        let analyzer = LogAnalyzer::new(2, 2);
        analyzer.ingest("INFO: ping");
        let report = analyzer.shutdown_and_report();
        assert_eq!(report.total_processed, 1);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Architecture Trade-off: প্রতিটি log-এ `RwLock::write()` নেওয়া হচ্ছে; extreme throughput-এ
//    প্রতিটি worker thread-local `HashMap`-এ count জমিয়ে শেষে merge (Map-Reduce) করলে lock contention শূন্য হবে!
// 2. Graceful Drain Pattern: `shutdown_and_report(mut self)` ownership নেয়, যাতে shutdown-এর পর আর
//    কেউ `ingest()` কল করতে না পারে — Rust-এর Affine Type System-এর দারুণ ব্যবহার!
