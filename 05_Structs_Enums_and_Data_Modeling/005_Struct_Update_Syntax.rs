//! # 005: Struct Update Syntax & `Default` Trait (স্ট্রাক্ট আপডেট সিনট্যাক্স)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! বড় Configuration struct (যেমন HTTP Client Config বা Server Options)-এ ১০–২০টি field থাকে।
//! প্রতিবার সবগুলো field হাতে না লিখে `Default::default()` ও `..base` (Struct Update Syntax)
//! ব্যবহার করে কেবল প্রয়োজনীয় ১–২টি field override করা Rust-এর অত্যন্ত idiomatic প্যাটার্ন।
//!
//! ## Core Concepts:
//! - সিনট্যাক্স: `ServerConfig { port: 9090, ..ServerConfig::default() }`।
//! - **Ownership সতর্কতা**: `..other` ব্যবহার করলে `other`-এর ভেতরে থাকা non-`Copy` field-গুলো
//!   (যেমন `String`, `Vec`) **move** হয়ে যায়! তবে `Copy` field (যেমন `u16`, `bool`) copy হয়।
//! - `#[derive(Default)]` সব primitive-এ `0`/`false` ও `String`-এ `""` বসায়; কাস্টম default
//!   মানের জন্য `impl Default` লিখতে হয়।

#[derive(Debug, Clone, PartialEq)]
struct ServerConfig {
    host: String,
    port: u16,
    max_connections: usize,
    tls_enabled: bool,
    timeout_ms: u64,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: String::from("127.0.0.1"),
            port: 8080,
            max_connections: 1024,
            tls_enabled: false,
            timeout_ms: 5000,
        }
    }
}

fn main() {
    println!("=== 005: Struct Update Syntax ===");

    // 1. `Default`-এর ওপর কেবল `port` ও `tls_enabled` override করা
    let prod_cfg = ServerConfig {
        port: 443,
        tls_enabled: true,
        ..ServerConfig::default()
    };
    println!("Production Config: {:?}", prod_cfg);

    // 2. Ownership ও Partial Move-এর সাবধানতা:
    let base = ServerConfig::default();
    let staging = ServerConfig {
        host: String::from("staging.internal"), // নতুন `String` দিলাম, তাই `base.host` move হয়নি!
        port: 8443,
        ..base // এখানে কেবল `Copy` fields (`max_connections`, `tls_enabled`, `timeout_ms`) কপি হয়েছে!
    };
    println!("Staging: {:?}", staging);
    // যেহেতু `base.host` move হয়নি, আমরা এখনো `base` ব্যবহার করতে পারি!
    println!("Base is still completely valid: {:?}", base);

    // যদি `staging2`-এ `host` override না করতাম, তবে `base.host` move হয়ে যেত এবং `base` আর পুরোপুরি usable থাকত না।
    let staging2 = ServerConfig {
        port: 9000,
        ..base
    };
    println!("Staging2 took ownership of base.host: {}", staging2.host);
    // কিন্তু `base.port` (Copy field) এখনো পড়া যাবে:
    println!("Base port still accessible: {}", base.port);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_and_update_syntax() {
        let cfg = ServerConfig {
            port: 3000,
            ..Default::default()
        };
        assert_eq!(cfg.host, "127.0.0.1");
        assert_eq!(cfg.port, 3000);
        assert_eq!(cfg.max_connections, 1024);
    }

    #[test]
    fn test_non_moving_update_when_non_copy_overridden() {
        let base = ServerConfig::default();
        let derived = ServerConfig {
            host: String::from("0.0.0.0"),
            ..base
        };
        assert_eq!(base.host, "127.0.0.1");
        assert_eq!(derived.host, "0.0.0.0");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `..other` সবসময় struct literal-এর **সবার শেষে** লিখতে হয় এবং এর পরে কোনো কমা (`,`) থাকে না।
// 2. Production API Design: আপনার Configuration struct-এ যদি `Default` থাকে, তবে users খুব
//    সহজেই `Config { timeout_ms: 100, ..Default::default() }` লিখতে পারবে। তবে যদি কোনো field
//    নতুন ভার্সনে যোগ করেন, তাও caller-দের কোড ভাঙবে না—যদি না `#[non_exhaustive]` থাকে!
//    (বড় লাইব্রেরিতে `#[non_exhaustive]` দিলে বাইরের crate `..Default::default()` ব্যবহার করতে পারে না)।
