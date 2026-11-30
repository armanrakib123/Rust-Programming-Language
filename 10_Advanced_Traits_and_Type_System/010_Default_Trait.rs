//! # `Default` Trait ও Struct Update Syntax (`..Default::default()`)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Microservice configuration, HTTP client options, এবং Builder pattern-এ
//!   sensible defaults প্রদান করতে `Default` সর্বত্র ব্যবহৃত হয়।
//! - `std::mem::take` ও `std::mem::replace`-এর মতো ownership-transferring API-গুলো `Default`
//!   এর উপর নির্ভর করে (zero-allocation swap)।
//!
//! Core Concepts:
//! - `#[derive(Default)]` ব্যবহার করা যায় যদি সব field `Default` implement করে (এবং Enum-এ
//!   `#[default]` attribute দেওয়া যায় Rust 1.62+ থেকে)।
//! - যখন default মান zero/empty নয় (যেমন `timeout_ms: 3000`), তখন manual `impl Default` লিখতে হয়।
//! - Struct update syntax: `ServerConfig { port: 9090, ..Default::default() }`।
//!
//! Time & Space Complexity:
//! - `O(1)` stack initialization (যদি না বড় heap buffer allocate করে)।

/// সার্ভারের রিকোয়েস্ট লগ লেভেল (Enum-এ `#[default]` ব্যবহার)
#[derive(Debug, PartialEq, Eq, Default)]
pub enum LogLevel {
    Debug,
    #[default]
    Info,
    Warn,
    Error,
}

/// প্রোডাকশন সার্ভার কনফিগারেশন; এখানে `port` বা `timeout_ms`-এর zero-value অর্থবহ নয়,
/// তাই manual `Default` implementation করা হয়েছে।
#[derive(Debug, PartialEq, Eq)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub max_connections: usize,
    pub timeout_ms: u64,
    pub log_level: LogLevel,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: String::from("127.0.0.1"),
            port: 8080,
            max_connections: 1024,
            timeout_ms: 5000,
            log_level: LogLevel::default(),
        }
    }
}

/// `std::mem::take` ডেমো: `&mut ServerConfig` থেকে `host` (String) বের করে নেয়
/// কোনো clone ছাড়াই, এবং সেই জায়গায় `String::default()` (অর্থাৎ empty string) বসিয়ে দেয়।
pub fn extract_host_without_clone(cfg: &mut ServerConfig) -> String {
    std::mem::take(&mut cfg.host)
}

fn main() {
    // শুধু port এবং log_level পরিবর্তন করে বাকি সব default নেওয়া হলো
    let custom_cfg = ServerConfig {
        port: 9000,
        log_level: LogLevel::Debug,
        ..Default::default()
    };

    println!("Custom config: {:?}", custom_cfg);

    let mut mutable_cfg = ServerConfig::default();
    let owned_host = extract_host_without_clone(&mut mutable_cfg);
    println!("Extracted host: '{}', remaining host: '{}'", owned_host, mutable_cfg.host);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_server_config_defaults_and_override() {
        let cfg = ServerConfig {
            port: 3000,
            ..Default::default()
        };
        assert_eq!(cfg.host, "127.0.0.1");
        assert_eq!(cfg.port, 3000);
        assert_eq!(cfg.max_connections, 1024);
        assert_eq!(cfg.log_level, LogLevel::Info);
    }

    #[test]
    fn test_mem_take_uses_default() {
        let mut cfg = ServerConfig::default();
        let taken = extract_host_without_clone(&mut cfg);
        assert_eq!(taken, "127.0.0.1");
        assert!(cfg.host.is_empty()); // `String::default()` = ""
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `Default` vs `new()`: Rust API Guidelines অনুযায়ী যদি `new()` কোনো argument না নেয়,
//    তবে `Default`-ও implement করা উচিত যাতে generic code (`T: Default`) কাজ করে।
// 2. Derive Pitfall with Generics: `#[derive(Default)] struct Wrapper<T>(Option<T>);` দিলে
//    `T: Default` bound যোগ হয়ে যায়, যদিও `Option<T>` সব `T`-র জন্যই `None` হতে পারে!
//    এই ক্ষেত্রে manual `impl<T> Default for Wrapper<T>` লেখা ভালো।
// 3. `std::mem::take(&mut field)` ইন্টারভিউয়ের ownership puzzle সমাধানের প্রিয় অস্ত্র!
