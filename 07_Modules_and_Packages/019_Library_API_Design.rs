//! # 019: Library API Design (Rust API Guidelines: Builder, Newtype, `#[non_exhaustive]`, `impl AsRef`)
//!
//! এই ফাইলে Production-grade Rust Library API ডিজাইনের স্বর্ণনিয়মগুলো (Rust API Guidelines)
//! উদাহরণসহ দেখানো হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - একটি পাবলিক লাইব্রেরির API একবার রিলিজ করলে SemVer breaking change ছাড়া বদলানো যায় না।
//! - `#[non_exhaustive]`, **Builder Pattern**, **Newtype Pattern**, এবং **Generic Borrow Parameters**
//!   (`AsRef<str>`, `Into<String>`) ব্যবহার করলে API হয় ergonomic, zero-cost এবং future-proof!

use std::time::Duration;

/// ১. Newtype Pattern: Primitive obsession দূর করে (Seconds এবং Milliseconds গুলিয়ে ফেলা অসম্ভব!)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeoutMs(pub u64);

/// ২. `#[non_exhaustive]` Enum: ভবিষ্যতে নতুন variant যোগ করলেও caller-এর `match` ভাঙবে না!
#[non_exhaustive]
#[derive(Debug, PartialEq)]
pub enum ClientError {
    NetworkTimeout,
    Unauthorized,
    InvalidUrl(String),
}

/// ৩. Builder Pattern: অনেক optional configuration থাকলেও clean constructor
#[derive(Debug)]
pub struct HttpClientConfig {
    base_url: String,
    timeout: Duration,
    max_retries: u32,
}

pub struct HttpClientBuilder {
    base_url: String,
    timeout: Duration,
    max_retries: u32,
}

impl HttpClientConfig {
    /// Generic `Into<String>`: caller `&str` বা `String` দুটোই দিতে পারবে!
    pub fn builder(base_url: impl Into<String>) -> HttpClientBuilder {
        HttpClientBuilder {
            base_url: base_url.into(),
            timeout: Duration::from_secs(5),
            max_retries: 3,
        }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    pub fn max_retries(&self) -> u32 {
        self.max_retries
    }
}

impl HttpClientBuilder {
    pub fn timeout_ms(mut self, ms: TimeoutMs) -> Self {
        self.timeout = Duration::from_millis(ms.0);
        self
    }

    pub fn max_retries(mut self, retries: u32) -> Self {
        self.max_retries = retries;
        self
    }

    pub fn build(self) -> Result<HttpClientConfig, ClientError> {
        if !self.base_url.starts_with("https://") {
            return Err(ClientError::InvalidUrl(self.base_url));
        }
        Ok(HttpClientConfig {
            base_url: self.base_url,
            timeout: self.timeout,
            max_retries: self.max_retries,
        })
    }
}

/// ৪. Flexible parameter using `AsRef<str>` (Accepts `&str`, `String`, `&String`, `Box<str>`)
pub fn normalize_endpoint(path: impl AsRef<str>) -> String {
    format!("/{}", path.as_ref().trim_start_matches('/'))
}

fn main() {
    let cfg = HttpClientConfig::builder("https://api.stripe.com")
        .timeout_ms(TimeoutMs(1500))
        .max_retries(5)
        .build()
        .expect("Valid HTTPS config");

    println!(
        "Built Client -> url={}, timeout={:?}, retries={}",
        cfg.base_url(),
        cfg.timeout(),
        cfg.max_retries()
    );

    // AsRef<str> এর নমনীয়তা
    println!("Endpoint 1: {}", normalize_endpoint("v1/charges"));
    println!("Endpoint 2: {}", normalize_endpoint(String::from("/v1/refunds")));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builder_validates_https() {
        let err = HttpClientConfig::builder("http://insecure.com").build().unwrap_err();
        assert_eq!(err, ClientError::InvalidUrl("http://insecure.com".into()));
    }

    #[test]
    fn test_builder_defaults_and_overrides() {
        let cfg = HttpClientConfig::builder("https://google.com")
            .timeout_ms(TimeoutMs(250))
            .build()
            .unwrap();
        assert_eq!(cfg.timeout(), Duration::from_millis(250));
        assert_eq!(cfg.max_retries(), 3); // Default
    }

    #[test]
    fn test_as_ref_flexibility() {
        assert_eq!(normalize_endpoint("users"), "/users");
        assert_eq!(normalize_endpoint(String::from("///users")), "/users");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. **Parse, Don't Validate** + **Make Illegal States Unrepresentable**: `TimeoutMs(u64)` ব্যবহার
//    করলে কেউ ভুল করে seconds-এর জায়গায় milliseconds pass করতে পারবে না (Compile-time Type Safety!)।
// 2. Public struct-এ নতুন field যোগ করা হলো SemVer Breaking Change—যদি struct-টির সব field public হয়।
//    তাই fields private রাখুন অথবা `#[non_exhaustive]` ব্যবহার করুন।
// 3. Function যদি শুধু read করে তবে `impl AsRef<str>` বা `&str` নিন; যদি ownership store করতে হয়
//    তবে `impl Into<String>` নিন (যাতে caller `String` move করলে কোনো extra clone না হয়)।
