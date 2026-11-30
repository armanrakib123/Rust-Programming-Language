//! # `Display` ও `Debug` Traits (`std::fmt::{Display, Debug}`)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Production telemetry, structured logging, error messages, এবং sensitive data masking
//!   (যেমন API key বা password লগে প্রিন্ট না করা)—এসবের জন্য `Debug` ও `Display` কাস্টমাইজ করা জরুরি।
//! - `Display` (`{}`) end-user বা HTTP response-এর জন্য; `Debug` (`{:?}` / `{:#?}`) ডেভেলপারদের জন্য।
//!
//! Core Concepts:
//! - `Display` implement করলে `ToString` blanket trait-এর মাধ্যমে `.to_string()` স্বয়ংক্রিয়ভাবে পাওয়া যায়!
//! - Security Best Practice: যে struct-এ secret/token থাকে, সেখানে `#[derive(Debug)]` না দিয়ে
//!   manual `fmt::Debug` লিখে `[REDACTED]` প্রিন্ট করা উচিত।
//! - `write!(f, ...)` ব্যবহার করা হয় যাতে heap-এ intermediate `String` allocate না করে সরাসরি
//!   output stream-এ লেখা যায় (zero-allocation formatting)।
//!
//! Time & Space Complexity:
//! - `O(N)` where `N` is output character length; সরাসরি `Formatter` buffer-এ লেখে।

use std::fmt;

/// একটি Production API Client Credentials struct।
/// এখানে `api_secret` কখনোই লগে ফাঁস হওয়া উচিত নয়!
pub struct ApiCredential {
    pub client_id: String,
    api_secret: String,
    pub environment: &'static str,
}

impl ApiCredential {
    pub fn new(client_id: &str, api_secret: &str, environment: &'static str) -> Self {
        Self {
            client_id: client_id.to_string(),
            api_secret: api_secret.to_string(),
            environment,
        }
    }

    pub fn secret_len(&self) -> usize {
        self.api_secret.len()
    }
}

/// Custom `Debug`: ডেভেলপার ডিবাগিংয়ের সময়ও গোপন `api_secret` mask করে `[REDACTED]` দেখাবে।
impl fmt::Debug for ApiCredential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ApiCredential")
            .field("client_id", &self.client_id)
            .field("api_secret", &"[REDACTED]")
            .field("environment", &self.environment)
            .finish()
    }
}

/// Custom `Display`: ইউজার-ফ্রেন্ডলি ও সংক্ষিপ্ত ফরম্যাট (`{}` ব্যবহার করে)
impl fmt::Display for ApiCredential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Client({}) [env={}]", self.client_id, self.environment)
    }
}

fn main() {
    let cred = ApiCredential::new("svc-payments-01", "super_secret_token_999", "production");

    // `{}` ব্যবহার করলে Display কল হয়
    println!("Display: {}", cred);
    // `{:?}` ব্যবহার করলে custom Debug কল হয় (Secret সুরক্ষিত থাকে!)
    println!("Debug: {:?}", cred);
    // `Display` থাকার কারণে `.to_string()` বিনামূল্যে পাওয়া গেছে
    let as_string = cred.to_string();
    println!("ToString length: {}, secret len: {}", as_string.len(), cred.secret_len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_debug_redacts_secret() {
        let cred = ApiCredential::new("id_123", "my_top_secret", "staging");
        let dbg_str = format!("{:?}", cred);
        assert!(dbg_str.contains("id_123"));
        assert!(dbg_str.contains("[REDACTED]"));
        assert!(!dbg_str.contains("my_top_secret"));
    }

    #[test]
    fn test_display_and_to_string() {
        let cred = ApiCredential::new("billing", "xyz", "prod");
        assert_eq!(cred.to_string(), "Client(billing) [env=prod]");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Security Pitfall: `#[derive(Debug)]` convenience হলেও Password/JWT/PII struct-এ এটি
//    ব্যবহার করলে log aggregator-এ (Datadog/CloudWatch) sensitive data leak হয়।
// 2. `ToString` কখনো সরাসরি implement করবেন না; `fmt::Display` implement করলেই standard
//    library-র blanket `impl<T: fmt::Display + ?Sized> ToString for T` কাজ করে।
// 3. `f.debug_struct(...)` / `f.debug_list(...)` ব্যবহার করলে pretty-print (`{:#?}`)
//    স্বয়ংক্রিয়ভাবে কাজ করে।
