//! # Custom Error Types - Struct-ভিত্তিক সমৃদ্ধ এরর ডিজাইন ও Size Optimization
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! সব সময় শুধু `enum` যথেষ্ট নয়। যখন প্রতিটি এররের সাথে কমন মেটাডেটা (যেমন `timestamp`,
//! `trace_id`, `error_code`, `source`, বা `file_line`) রাখতে হয়, তখন একটি **Struct-based Error Type**
//! (অথবা Struct + Enum সংমিশ্রণ) ব্যবহার করা হয়। যেমন `std::io::Error` নিজেই একটি Struct যা
//! ভেতরে `ErrorKind` enum ও অতিরিক্ত কনটেক্সট বহন করে!
//!
//! ## Core Concepts:
//! 1. **Struct + Kind Pattern**: `pub struct ApiError { kind: ApiErrorKind, trace_id: u64, ... }`
//!    এতে API-এর ভেতরের স্ট্রাকচার এনক্যাপসুলেট করা যায় (যেমন `std::io::Error`)।
//! 2. **Thin Error Optimization (`Box<Inner>`)**: `Result<T, E>`-এর সাইজ কমাতে বড় এরর
//!    ডেটাকে Heap-এ `Box` করে Stack-এ মাত্র 8 bytes (1 pointer) রাখা!

use std::error::Error;
use std::fmt;
use std::mem::size_of;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    Validation,
    Authentication,
    Database,
    Timeout,
}

/// মূল ডেটা যা Heap-এ রাখা যেতে পারে যাতে `Result<T, ServiceError>` হালকা থাকে।
#[derive(Debug)]
struct ErrorInner {
    kind: ErrorKind,
    message: String,
    trace_id: String,
    retryable: bool,
}

/// পাবলিক Struct-ভিত্তিক Custom Error Type।
/// `Box<ErrorInner>` ব্যবহারের ফলে `ServiceError`-এর স্ট্যাক সাইজ মাত্র ৮ বাইট (১টি পয়েন্টার)!
#[derive(Debug)]
pub struct ServiceError {
    inner: Box<ErrorInner>,
}

impl ServiceError {
    /// কনস্ট্রাক্টর ফাংশন
    pub fn new(kind: ErrorKind, message: impl Into<String>, trace_id: impl Into<String>) -> Self {
        let retryable = matches!(kind, ErrorKind::Timeout | ErrorKind::Database);
        Self {
            inner: Box::new(ErrorInner {
                kind,
                message: message.into(),
                trace_id: trace_id.into(),
                retryable,
            }),
        }
    }

    pub fn kind(&self) -> ErrorKind {
        self.inner.kind
    }

    pub fn trace_id(&self) -> &str {
        &self.inner.trace_id
    }

    pub fn is_retryable(&self) -> bool {
        self.inner.retryable
    }
}

impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{:?} | trace={}] {}",
            self.inner.kind, self.inner.trace_id, self.inner.message
        )
    }
}

impl Error for ServiceError {}

/// উদাহরণ ফাংশন যা `ServiceError` রিটার্ন করে।
fn execute_query(sql: &str, trace_id: &str) -> Result<usize, ServiceError> {
    if sql.trim().is_empty() {
        return Err(ServiceError::new(
            ErrorKind::Validation,
            "SQL কুয়েরি খালি হতে পারে না",
            trace_id,
        ));
    }
    if sql.contains("DROP TABLE") {
        return Err(ServiceError::new(
            ErrorKind::Authentication,
            "DROP TABLE চালানোর অনুমতি নেই",
            trace_id,
        ));
    }
    Ok(42)
}

fn main() {
    println!("=== Struct-based Custom Error Types & Size Optimization ===");

    // Box<ErrorInner> ব্যবহারের কারণে Stack সাইজ কত ছোট হয়েছে তা দেখুন!
    println!("size_of::<ErrorInner>() = {} bytes", size_of::<ErrorInner>());
    println!("size_of::<ServiceError>() = {} bytes", size_of::<ServiceError>());
    println!(
        "size_of::<Result<u64, ServiceError>>() = {} bytes",
        size_of::<Result<u64, ServiceError>>()
    );

    match execute_query("", "req-987") {
        Ok(rows) => println!("ফলাফল: {} সারি", rows),
        Err(e) => println!(
            "এরর ধরা পড়েছে: {} (Kind={:?}, Retryable={})",
            e,
            e.kind(),
            e.is_retryable()
        ),
    }

    match execute_query("DROP TABLE users", "req-988") {
        Ok(rows) => println!("ফলাফল: {} সারি", rows),
        Err(e) => println!("নিরাপত্তা ত্রুটি [trace={}]: {}", e.trace_id(), e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_service_error_stack_size() {
        // Box ব্যবহার করায় ServiceError একটি মাত্র pointer-এর সমান (8 bytes on 64-bit)
        assert_eq!(size_of::<ServiceError>(), size_of::<usize>());
    }

    #[test]
    fn test_execute_query_errors() {
        let err1 = execute_query("   ", "t1").unwrap_err();
        assert_eq!(err1.kind(), ErrorKind::Validation);
        assert_eq!(err1.trace_id(), "t1");
        assert!(!err1.is_retryable());

        let err2 = execute_query("DROP TABLE accounts", "t2").unwrap_err();
        assert_eq!(err2.kind(), ErrorKind::Authentication);
    }

    #[test]
    fn test_execute_query_ok() {
        assert_eq!(execute_query("SELECT * FROM orders", "t3").unwrap(), 42);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. "কেন `std::io::Error` এবং `anyhow::Error` ভেতরে `Box` ব্যবহার করে?"
//    উত্তর: কারণ Rust-এ `Result<T, E>` stack-এ রিটার্ন হয়। যদি `E`-এর সাইজ ৬৪ বাইট হয়, তবে
//    ফাংশনটি যখন `Ok(u64)` রিটার্ন করবে (99.9% হ্যাপি পাথ!), তখনও CPU-কে ৬৪+ বাইট কপি/মুভ করতে হবে।
//    `Box` ব্যবহার করলে `E` মাত্র ৮ বাইট হয়, ফলে Happy Path অত্যন্ত দ্রুত (cache-friendly) থাকে!
// ২. এই প্যাটার্নকে **Thin Error / Boxed Error Pattern** বলা হয়।
