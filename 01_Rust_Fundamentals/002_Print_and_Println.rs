//! # 002: Print and Println (আউটপুট স্ট্রিম ও ফরম্যাটিং ম্যাক্রো)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! প্রোডাকশন CLI ও ব্যাকএন্ড সার্ভিসে `stdout` (`print!`/`println!`) বনাম `stderr`
//! (`eprint!`/`eprintln!`) আলাদা রাখা জরুরি, যাতে Unix পাইপ (`app | jq`) ব্যবহার করলে
//! এরর লগ ডেটা স্ট্রিমকে নষ্ট না করে। পাশাপাশি `println!` প্রতিবার `Mutex` লক নেয়—লুপে
//! উচ্চ-পারফরম্যান্স আউটপুটের জন্য `BufWriter<StdoutLock>` জানা দরকার।
//!
//! ## Core Formatting Specifiers
//! - `{}`   -> `Display` trait (মানুষের পড়ার উপযোগী আউটপুট)
//! - `{:?}` -> `Debug` trait (ডেভেলপার ডিবাগিং)
//! - `{:#?}`-> Pretty-print `Debug` (ইন্ডেন্টেড আউটপুট)
//! - `{:08b}`, `{:#x}`, `{:.2}` -> Binary, Hex, Float precision

use std::io::{self, BufWriter, Write};

#[derive(Debug)]
struct Metric {
    name: &'static str,
    latency_ms: f64,
}

/// একাধিক লাইন লেখার সময় প্রতিবার stdout লক এড়াতে `BufWriter` ব্যবহার করা হয়।
/// Time Complexity: O(n) buffered writes -> syscall অনেক কমে যায়!
fn write_report_buffered<W: Write>(writer: &mut W, items: &[&str]) -> io::Result<()> {
    for (idx, item) in items.iter().enumerate() {
        writeln!(writer, "{:02}: {}", idx + 1, item)?;
    }
    writer.flush()
}

fn format_metric_summary(m: &Metric) -> String {
    // Positional ও Named arguments একসাথে ব্যবহার
    format!("Metric({name}): {val:.2} ms", name = m.name, val = m.latency_ms)
}

fn main() {
    // 1. Standard output (newline সহ ও ছাড়া)
    print!("Loading system... ");
    println!("Done!");

    // 2. Standard error (লগ বা ওয়ার্নিংয়ের জন্য)
    eprintln!("[WARN] Simulated diagnostic message on stderr");

    // 3. Number formatting (Binary, Hex, Padding)
    let flags: u8 = 0b1010_0101;
    println!("Flags -> dec: {}, hex: {:#04x}, bin: {:08b}", flags, flags, flags);

    // 4. Display vs Debug vs Pretty Debug
    let metric = Metric { name: "db_query", latency_ms: 12.3456 };
    println!("Display-like: {}", format_metric_summary(&metric));
    println!("Pretty Debug:\n{:#?}", metric);

    // 5. High-throughput buffered stdout lock
    let stdout = io::stdout();
    let mut handle = BufWriter::new(stdout.lock());
    let _ = write_report_buffered(&mut handle, &["alpha", "beta", "gamma"]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_metric_precision() {
        let m = Metric { name: "rpc", latency_ms: 3.14159 };
        assert_eq!(format_metric_summary(&m), "Metric(rpc): 3.14 ms");
    }

    #[test]
    fn test_buffered_writer_output() {
        let mut buf: Vec<u8> = Vec::new();
        write_report_buffered(&mut buf, &["first", "second"]).unwrap();
        let out = String::from_utf8(buf).unwrap();
        assert_eq!(out, "01: first\n02: second\n");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Performance Pitfall: প্রতিযোগিতামূলক প্রোগ্রামিং (CP) বা লগ-ইনজেশন সার্ভিসে লুপের ভেতর
//    ১০,০০০ বার `println!` কল করলে প্রতিবার `stdout` লক/আনলক ও ফ্লাশ হয় (অত্যন্ত ধীর)।
//    সমাধান: `BufWriter::new(io::stdout().lock())` এবং `writeln!()` ব্যবহার করুন।
// 2. `print!` Buffering: `print!` নিউলাইন না থাকায় টার্মিনালে সাথে সাথে দেখা নাও যেতে পারে
//    (line-buffered stdout); তাৎক্ষণিক প্রম্পটের জন্য `io::stdout().flush()` কল করতে হয়।
