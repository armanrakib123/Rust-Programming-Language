//! # Mini Project: High-Throughput Streaming Log Analytics Engine
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Google/Datadog/CloudWatch-এর মতো observability pipeline-এ raw log lines স্ট্রিমিং করে
//!   parse, filter, window-aggregate এবং alert trigger করতে Closures (`Fn`/`FnMut`/`FnOnce`)
//!   এবং Custom Iterators একসাথে ব্যবহৃত হয়।
//!
//! এই প্রোজেক্টে ব্যবহৃত কনসেপ্টসমূহ:
//! - Custom `Iterator` (`LogLineParser`) যা zero-copy `&'a str` slices parse করে।
//! - Higher-order function with `FnMut` alert hook + `Fn` filter predicate।
//! - `filter_map`, `fold`, `take`, এবং `collect` দিয়ে zero-waste data pipeline।
//!
//! Time & Space Complexity:
//! - `O(N)` single-pass parsing ও aggregation; কোনো অপ্রয়োজনীয় intermediate `Vec` নেই।

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Severity {
    Info,
    Warn,
    Error,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParsedLog<'a> {
    pub timestamp_ms: u64,
    pub severity: Severity,
    pub service: &'a str,
    pub latency_ms: u64,
}

/// ১. Custom Zero-Copy Log Stream Iterator
/// ফরম্যাট: `"1700000100|ERROR|payments|420"`
pub struct LogParserIter<'a, I>
where
    I: Iterator<Item = &'a str>,
{
    lines: I,
}

impl<'a, I> LogParserIter<'a, I>
where
    I: Iterator<Item = &'a str>,
{
    pub fn new(lines: I) -> Self {
        Self { lines }
    }
}

impl<'a, I> Iterator for LogParserIter<'a, I>
where
    I: Iterator<Item = &'a str>,
{
    type Item = Result<ParsedLog<'a>, &'a str>;

    fn next(&mut self) -> Option<Self::Item> {
        // খালি লাইন ও কমেন্ট (`#`) এড়িয়ে পরের লাইন নেওয়া
        let line = loop {
            match self.lines.next() {
                Some(l) if l.trim().is_empty() || l.trim_start().starts_with('#') => continue,
                Some(l) => break l.trim(),
                None => return None,
            }
        };

        let mut parts = line.split('|');
        let parsed = (|| -> Option<ParsedLog<'a>> {
            let timestamp_ms = parts.next()?.parse::<u64>().ok()?;
            let sev_str = parts.next()?;
            let severity = match sev_str {
                "INFO" => Severity::Info,
                "WARN" => Severity::Warn,
                "ERROR" => Severity::Error,
                _ => return None,
            };
            let service = parts.next()?;
            let latency_ms = parts.next()?.parse::<u64>().ok()?;
            if parts.next().is_some() {
                return None; // Extra unexpected column
            }
            Some(ParsedLog {
                timestamp_ms,
                severity,
                service,
                latency_ms,
            })
        })();

        Some(parsed.ok_or(line))
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ServiceReport {
    pub total_events: usize,
    pub error_count: usize,
    pub max_latency_ms: u64,
}

/// ২. Pipeline Orchestrator:
/// - `predicate: F` (`Fn`) দিয়ে কোন লগগুলো রাখতে হবে তা বাছাই করে
/// - `on_malformed: H` (`FnMut`) দিয়ে corrupted লাইন রিপোর্ট করে
/// - `fold` দিয়ে service-wise রিপোর্ট তৈরি করে
pub fn analyze_logs<'a, I, F, H>(
    raw_lines: I,
    predicate: F,
    mut on_malformed: H,
) -> HashMap<&'a str, ServiceReport>
where
    I: IntoIterator<Item = &'a str>,
    F: Fn(&ParsedLog<'a>) -> bool,
    H: FnMut(&'a str),
{
    LogParserIter::new(raw_lines.into_iter())
        .filter_map(|res| match res {
            Ok(entry) => Some(entry),
            Err(bad_line) => {
                on_malformed(bad_line);
                None
            }
        })
        .filter(|entry| predicate(entry))
        .fold(HashMap::new(), |mut acc, entry| {
            let rep = acc.entry(entry.service).or_default();
            rep.total_events += 1;
            if entry.severity == Severity::Error {
                rep.error_count += 1;
            }
            if entry.latency_ms > rep.max_latency_ms {
                rep.max_latency_ms = entry.latency_ms;
            }
            acc
        })
}

fn main() {
    let raw_stream = [
        "# production logs batch",
        "1000|INFO|auth|15",
        "1005|ERROR|payments|620",
        "corrupted_line_xyz",
        "1010|WARN|payments|180",
        "1015|ERROR|auth|310",
    ];

    let mut bad_lines = Vec::new();
    let min_ts = 1002;

    // `Fn` predicate ও `FnMut` error collector একসাথে!
    let report = analyze_logs(
        raw_stream,
        |log| log.timestamp_ms >= min_ts,
        |bad| bad_lines.push(bad),
    );

    println!("Malformed lines: {:?}", bad_lines);
    println!("Service summary (ts >= {}): {:?}", min_ts, report);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_analytics_pipeline() {
        let logs = [
            "100|INFO|api|10",
            "",
            "# comment",
            "200|ERROR|api|250",
            "bad|data",
            "300|ERROR|db|900",
        ];
        let mut malformed = Vec::new();
        let summary = analyze_logs(logs, |l| l.latency_ms >= 50, |b| malformed.push(b));

        assert_eq!(malformed, vec!["bad|data"]);
        assert_eq!(
            summary.get("api"),
            Some(&ServiceReport {
                total_events: 1,
                error_count: 1,
                max_latency_ms: 250
            })
        );
        assert_eq!(
            summary.get("db"),
            Some(&ServiceReport {
                total_events: 1,
                error_count: 1,
                max_latency_ms: 900
            })
        );
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Zero-Copy Parsing (`ParsedLog<'a>`): `String` allocate না করে মূল buffer-এর `&'a str`
//    slice ধার করে রাখায় throughput বহুগুণ বেড়ে যায়!
// 2. IIFE Closure for `?` inside `Iterator::next`: `(|| -> Option<_> { ... })()` প্যাটার্নটি
//    `next()`-এর ভেতর `?` operator ব্যবহার করে clean parsing করার একটি দুর্দান্ত Rust idiom।
