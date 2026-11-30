//! # Error Source Chains - মূল কারণ (Root Cause) খুঁজে বের করার শৃঙ্খল
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! একটি মাইক্রোসার্ভিসে কোনো API কল ব্যর্থ হলে শুধু `"Request failed"` লগ করা যথেষ্ট নয়।
//! ডিবাগিংয়ের জন্য পুরো **Causal Chain** দরকার:
//! `HTTP 500 -> UserServiceError -> RepositoryError -> DbConnectionError -> TcpTimeout`।
//! `Error::source()` মেথড ব্যবহার করে আমরা একটি Linked List-এর মতো প্রথম লেয়ার থেকে
//! গভীরতম Root Cause পর্যন্ত ট্র্যাভার্স করতে পারি।
//!
//! ## Core Concepts:
//! 1. **Error Wrapping & `source()`**: প্রতিটি উচ্চতর এরর তার নিচের এররকে ধারণ করে এবং `source()`-এ ফেরত দেয়।
//! 2. **No Double Printing**: `Display`-এ চাইল্ড এরর প্রিন্ট না করে শুধু নিজের মেসেজ রাখা এবং `source()`
//!    দিয়ে চাইল্ডকে এক্সপোজ করা ভালো অনুশীলন (যাতে error chain reporter একই মেসেজ দুইবার না ছাপে)।
//! 3. **Iterating the Chain**: `while let Some(src) = current.source()` লুপ দিয়ে Root Cause বের করা।

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

/// লেয়ার ১ (সর্বনিম্ন): ডেটা পার্সিং এরর
#[derive(Debug)]
struct ParseConfigError {
    field: String,
    source: ParseIntError,
}

impl fmt::Display for ParseConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // লক্ষ্য করুন: এখানে self.source প্রিন্ট করা হয়নি, কারণ সেটি source() দিয়ে পাওয়া যাবে
        write!(f, "ফিল্ড '{}' পার্স করা যায়নি", self.field)
    }
}

impl Error for ParseConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

/// লেয়ার ২ (মধ্যবর্তী): ডাটাবেস কনফিগ লোড এরর
#[derive(Debug)]
struct DbInitError {
    db_name: String,
    source: ParseConfigError,
}

impl fmt::Display for DbInitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ডাটাবেস '{}' ইনিশিয়ালাইজ করতে ব্যর্থ", self.db_name)
    }
}

impl Error for DbInitError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

/// লেয়ার ৩ (সর্বোচ্চ): অ্যাপ্লিকেশন বুটস্ট্র্যাপ এরর
#[derive(Debug)]
struct AppStartupError {
    service: &'static str,
    source: Box<dyn Error + 'static>,
}

impl fmt::Display for AppStartupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "সার্ভিস '{}' চালু হতে ব্যর্থ হয়েছে", self.service)
    }
}

impl Error for AppStartupError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.source.as_ref())
    }
}

/// সম্পূর্ণ এরর চেইন ফরম্যাট করে একটি স্ট্রিং বা লগ রিপোর্ট তৈরি করার হেল্পার (anyhow-এর `:#` ফরম্যাটের মতো)।
fn format_error_chain(err: &(dyn Error + 'static)) -> String {
    let mut report = format!("Error: {}", err);
    let mut current = err.source();
    let mut depth = 1;
    while let Some(cause) = current {
        report.push_str(&format!("\n  Caused by [{}]: {}", depth, cause));
        current = cause.source();
        depth += 1;
    }
    report
}

/// এরর চেইন ট্র্যাভার্স করে গভীরতম Root Cause বের করা।
fn root_cause<'a>(err: &'a (dyn Error + 'static)) -> &'a (dyn Error + 'static) {
    let mut current = err;
    while let Some(next) = current.source() {
        current = next;
    }
    current
}

fn start_application(port_str: &str) -> Result<u16, AppStartupError> {
    let port = port_str.parse::<u16>().map_err(|parse_err| {
        let parse_cfg = ParseConfigError {
            field: String::from("DB_PORT"),
            source: parse_err,
        };
        let db_err = DbInitError {
            db_name: String::from("orders_primary"),
            source: parse_cfg,
        };
        AppStartupError {
            service: "OrderMicroservice",
            source: Box::new(db_err),
        }
    })?;
    Ok(port)
}

fn main() {
    println!("=== Error Source Chains ডেমো ===");

    match start_application("not_a_number") {
        Ok(port) => println!("সার্ভিস চলছে পোর্ট {}-এ", port),
        Err(err) => {
            println!("--- সম্পূর্ণ Error Chain ---");
            println!("{}", format_error_chain(&err));
            println!("--- Root Cause ---");
            println!("মূল কারণ: {}", root_cause(&err));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_chain_depth_and_root_cause() {
        let err = start_application("xyz").unwrap_err();
        let report = format_error_chain(&err);

        assert!(report.contains("OrderMicroservice"));
        assert!(report.contains("Caused by [1]: ডাটাবেস 'orders_primary'"));
        assert!(report.contains("Caused by [2]: ফিল্ড 'DB_PORT'"));
        assert!(report.contains("Caused by [3]:"));

        let root = root_cause(&err);
        assert!(root.is::<ParseIntError>());
    }

    #[test]
    fn test_startup_success() {
        assert_eq!(start_application("5432").unwrap(), 5432);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. Rust স্ট্যান্ডার্ড লাইব্রেরি গাইডলাইন: যদি একটি এরর `source()`-এ তার ভেতরের এরর রিটার্ন করে,
//    তবে `Display`-তে ভেতরের এররটি অন্তর্ভুক্ত করবেন না—নতুবা লগ রিপোর্টার একই মেসেজ ডুপ্লিকেট করবে।
// ২. `source()`-এ `&(dyn Error + 'static)` কেন? কারণ `'static` না থাকলে কলার কখনোই
//    `downcast_ref::<ConcreteType>()` ব্যবহার করে নির্দিষ্ট লো-লেভেল এরর ইনস্পেক্ট করতে পারবে না।
// ৩. `Error::description()` একটি deprecated মেথড—কখনোই নতুন কোডে এটি ব্যবহার বা ইমপ্লিমেন্ট করবেন না।
