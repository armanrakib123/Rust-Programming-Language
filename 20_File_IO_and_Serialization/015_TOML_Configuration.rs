//! # 015: TOML Configuration (টমল কনফিগারেশন হ্যান্ডলিং)
//!
//! ## Cargo.toml Dependencies:
//! ```toml
//! [dependencies]
//! serde = { version = "1.0", features = ["derive"] }
//! toml = "0.8"
//! ```
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এর অফিসিয়াল কনফিগ ফাইল ফরম্যাট হলো TOML (`Cargo.toml`, বিভিন্ন ডেবপস টুলিং)।
//! - হিউম্যান-রিডেবল, কমেন্ট সাপোর্ট করে এবং স্ট্রাকচার্ড কনফিগারেশনের জন্য আদর্শ।

pub struct AppConfig {
    pub server_port: u16,
    pub environment: String,
    pub enable_telemetry: bool,
}

impl AppConfig {
    pub fn parse_mock_toml(content: &str) -> Self {
        let mut port = 8080;
        let mut env = "production".to_string();
        let mut telemetry = true;

        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('#') || trimmed.is_empty() {
                continue;
            }
            if let Some((k, v)) = trimmed.split_once('=') {
                match k.trim() {
                    "port" => port = v.trim().parse().unwrap_or(port),
                    "env" => env = v.trim().trim_matches('"').to_string(),
                    "telemetry" => telemetry = v.trim().parse().unwrap_or(telemetry),
                    _ => {}
                }
            }
        }

        Self { server_port: port, environment: env, enable_telemetry: telemetry }
    }
}

fn main() {
    let toml_sample = r#"
        # Server Settings
        port = 9090
        env = "staging"
        telemetry = false
    "#;

    let cfg = AppConfig::parse_mock_toml(toml_sample);
    println!("Config Loaded -> Port: {}, Env: {}, Telemetry: {}", cfg.server_port, cfg.environment, cfg.enable_telemetry);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_toml_parsing() {
        let toml = "port = 3000\nenv = \"test\"";
        let cfg = AppConfig::parse_mock_toml(toml);
        assert_eq!(cfg.server_port, 3000);
        assert_eq!(cfg.environment, "test");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Environment Variable Overrides: প্রোডাকশনে 12-Factor App অনুযায়ী কনফিগ ফাইল পড়ার পর
//    এনভায়রনমেন্ট ভ্যারিয়েবল দিয়ে ওভাররাইড করার আর্কিটেকচার তৈরি করতে হয় (`figment` বা `config-rs` ক্রেট)।
