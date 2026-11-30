//! # 006: String Formatting (`format!`, `Display`, `Debug`, `write!`)
//!
//! এই ফাইলে Rust-এর formatting system, `std::fmt::Display`, `Debug`, এবং Zero-allocation `write!` macro আলোচনা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - `format!` প্রতিবার নতুন `String` allocate করে, কিন্তু `std::fmt::Write`-এর `write!(&mut buf, ...)`
//!   existing buffer-এ লিখে **Zero extra allocation** নিশ্চিত করে!
//! - Production logging ও custom error message-এ `Display` vs `Debug` পার্থক্য জানা বাধ্যতামূলক।

use std::fmt::{self, Write as FmtWrite};

#[derive(Debug)]
pub struct HttpRequestLog {
    pub method: &'static str,
    pub path: String,
    pub status: u16,
    pub latency_ms: f64,
}

// User-facing বা structured log output-এর জন্য Display implement করা
impl fmt::Display for HttpRequestLog {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `{:.2}` দিয়ে ২ দশমিক স্থান পর্যন্ত precision নির্ধারণ
        write!(
            f,
            "{} {} -> {} ({:.2} ms)",
            self.method, self.path, self.status, self.latency_ms
        )
    }
}

/// বিদ্যমান `String` buffer-এ সরাসরি append করে (কোনো intermediate String তৈরি হয় না)
pub fn append_metrics_line(buf: &mut String, key: &str, value: u64) -> fmt::Result {
    writeln!(buf, "metric{{name=\"{}\"}} {}", key, value)
}

fn main() {
    let req = HttpRequestLog {
        method: "GET",
        path: String::from("/api/v1/orders"),
        status: 200,
        latency_ms: 12.3456,
    };

    // Display ({}) vs Debug ({:?}) vs Pretty Debug ({:#?})
    println!("Display: {}", req);
    println!("Debug: {:?}", req);
    println!("Pretty Debug:\n{:#?}", req);

    // Alignment, Padding ও Number Base Formatting
    let id = 42;
    println!("Zero-padded (5 digits): {:05}", id);
    println!("Hex (uppercase): 0x{:04X}", 255);
    println!("Binary: {:08b}", 13);
    println!("Left aligned:  |{:<10}|", "Rust");
    println!("Right aligned: |{:>10}|", "Rust");
    println!("Center aligned:|{:^10}|", "Rust");

    // Named arguments ও Positional arguments (Rust 1.58+ inline capture)
    let user = "Rafiq";
    let score = 98.5;
    println!("Inline format: {user} scored {score:.1}%");

    // Existing buffer-এ write! ব্যবহার (Production high-performance pattern)
    let mut prom_output = String::with_capacity(128);
    append_metrics_line(&mut prom_output, "http_requests_total", 1024).unwrap();
    append_metrics_line(&mut prom_output, "db_errors_total", 0).unwrap();
    print!("Prometheus metrics:\n{}", prom_output);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_display_formatting() {
        let log = HttpRequestLog {
            method: "POST",
            path: String::from("/login"),
            status: 401,
            latency_ms: 3.5,
        };
        assert_eq!(log.to_string(), "POST /login -> 401 (3.50 ms)");
    }

    #[test]
    fn test_append_metrics_line() {
        let mut buf = String::new();
        append_metrics_line(&mut buf, "cpu", 80).unwrap();
        assert_eq!(buf, "metric{name=\"cpu\"} 80\n");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `ToString` আলাদাভাবে implement করার দরকার নেই; কোনো struct-এ `fmt::Display` implement করলেই
//    Blanket implementation-এর মাধ্যমে `.to_string()` স্বয়ংক্রিয়ভাবে পাওয়া যায়!
// 2. High-performance serialization-এ `format!` দিয়ে ছোট ছোট String বানিয়ে `push_str` না করে
//    সরাসরি `use std::fmt::Write; write!(&mut buffer, ...)` ব্যবহার করুন।
// 3. `println!` stdout-এ lock নেয়; তাই tight loop-এ হাজার হাজার `println!` I/O bottleneck তৈরি করে।
