//! # 019: Rust Environment Variables (রাস্ট এনভায়রনমেন্ট ভেরিয়েবলস)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! ১২-ফ্যাক্টর অ্যাপ (12-Factor App) এবং Rust টুলিং দুটি ক্ষেত্রেই Environment Variables অপরিহার্য:
//! ১) Compile-time env (`env!`, `option_env!`, `CARGO_PKG_VERSION`)
//! ২) Runtime env (`RUST_LOG`, `RUST_BACKTRACE`, `std::env::var`)।
//!
//! ## Key Environment Variables
//! - `RUST_BACKTRACE=1` বা `full`: Panic হলে stack trace দেখায়।
//! - `RUST_LOG=info,my_crate=debug`: `tracing`/`env_logger`-এ ডায়নামিক লগ ফিল্টারিং।
//! - `RUSTFLAGS="-D warnings"`: সরাসরি `rustc`-তে ফ্ল্যাগ পাস করা।
//! - `CARGO_TARGET_DIR`: শেয়ার্ড বিল্ড ক্যাশ ডিরেক্টরি নির্ধারণ।
//! - `RUSTC_WRAPPER=sccache`: কম্পাইলেশন ক্যাশিং।

/// Compile-time ও Runtime পরিবেশের তথ্য ধারণ করে।
#[derive(Debug)]
struct RuntimeConfig {
    app_name: &'static str,
    build_profile: &'static str,
    port: u16,
    log_level: String,
}

impl RuntimeConfig {
    /// এনভায়রনমেন্ট রিডার ক্লোজার নিয়ে টেস্টেবল কনফিগ লোডার (Dependency Injection প্যাটার্ন!)।
    fn from_env_with<F>(get_env: F) -> Result<Self, String>
    where
        F: Fn(&str) -> Option<String>,
    {
        let port_str = get_env("APP_PORT").unwrap_or_else(|| String::from("8080"));
        let port: u16 = port_str
            .parse()
            .map_err(|_| format!("Invalid APP_PORT: '{}'", port_str))?;

        if port == 0 {
            return Err(String::from("APP_PORT cannot be 0 in production config"));
        }

        let log_level = get_env("RUST_LOG").unwrap_or_else(|| String::from("info"));

        // `option_env!` ম্যাক্রো compile-time-এ পরিবেশ ভেরিয়েবল পড়ে; না থাকলে `None` দেয়।
        let app_name = option_env!("CARGO_PKG_NAME").unwrap_or("standalone_rustc_binary");
        let build_profile = if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        };

        Ok(Self {
            app_name,
            build_profile,
            port,
            log_level,
        })
    }

    fn from_system_env() -> Result<Self, String> {
        Self::from_env_with(|key| std::env::var(key).ok())
    }
}

fn main() {
    match RuntimeConfig::from_system_env() {
        Ok(cfg) => println!("Loaded runtime config: {:?}", cfg),
        Err(e) => eprintln!("Configuration error: {}", e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_default_env_values() {
        let cfg = RuntimeConfig::from_env_with(|_| None).unwrap();
        assert_eq!(cfg.port, 8080);
        assert_eq!(cfg.log_level, "info");
    }

    #[test]
    fn test_custom_env_override_without_mutating_process_env() {
        let mut fake_env = HashMap::new();
        fake_env.insert("APP_PORT", "9090".to_string());
        fake_env.insert("RUST_LOG", "debug".to_string());

        let cfg = RuntimeConfig::from_env_with(|k| fake_env.get(k).cloned()).unwrap();
        assert_eq!(cfg.port, 9090);
        assert_eq!(cfg.log_level, "debug");
    }

    #[test]
    fn test_invalid_port_returns_error() {
        let res = RuntimeConfig::from_env_with(|k| {
            if k == "APP_PORT" { Some("not_a_num".into()) } else { None }
        });
        assert!(res.is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Thread Safety Pitfall: টেস্টের ভেতরে `std::env::set_var` কল করা বিপজ্জনক (এবং Rust 2024
//    Edition-এ `unsafe`!), কারণ `cargo test` টেস্টগুলো parallel থ্রেডে চালায়। তাই উপরের মতো
//    closure/trait দিয়ে env lookup ইনজেক্ট করা ক্লিন আর্কিটেকচার!
// 2. `env!` vs `std::env::var`: `env!("GIT_SHA")` যদি কম্পাইল-টাইমে না থাকে তবে build fail হবে;
//    অন্যদিকে runtime secret (DB password) কখনোই `env!()` দিয়ে বাইনারিতে embed করবেন না।
