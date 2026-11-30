//! # 010: Binary Crates (`src/main.rs`, `src/bin/*.rs` & CLI Exit Codes)
//!
//! এই ফাইলে **Binary Crate** কীভাবে কাজ করে, একটি Package-এ একাধিক binary (`src/bin/`) রাখার নিয়ম
//! এবং Production CLI binary-তে ExitCode হ্যান্ডলিং আলোচনা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - একটি Microservice package-এ মূল server binary (`src/main.rs`) ছাড়াও admin CLI, DB migrator বা
//!   worker binary (`src/bin/migrator.rs`, `src/bin/worker.rs`) একই package-এ থাকতে পারে!
//! - Kubernetes/CI-CD-তে graceful error exit code (`ExitCode::FAILURE` বা non-zero code) ফেরত দেওয়া বাধ্যতামূলক।
//!
//! ## Multiple Binaries in One Package (`Cargo.toml`):
//! ```text
//! payment_service/
//! ├── Cargo.toml
//! └── src/
//!     ├── lib.rs             <-- Shared business logic
//!     ├── main.rs            <-- Default binary: `cargo run` বা `cargo run --bin payment_service`
//!     └── bin/
//!         ├── db_migrate.rs  <-- Extra binary: `cargo run --bin db_migrate`
//!         └── healthcheck.rs <-- Extra binary: `cargo run --bin healthcheck`
//! ```

use std::process::ExitCode;

/// ধরে নিন এটি `src/lib.rs`-এর shared application entrypoint
pub mod app_core {
    #[derive(Debug)]
    pub struct CliConfig {
        pub port: u16,
        pub env: String,
    }

    pub fn parse_args(args: &[String]) -> Result<CliConfig, String> {
        let port = match args.get(1) {
            Some(p) => p.parse::<u16>().map_err(|_| format!("Invalid port: {}", p))?,
            None => 8080,
        };
        let env = args.get(2).cloned().unwrap_or_else(|| "production".to_string());
        Ok(CliConfig { port, env })
    }

    pub fn run_server(cfg: &CliConfig) -> Result<(), String> {
        if cfg.port < 1024 && cfg.env == "local" {
            return Err("Privileged port (<1024) not allowed in local mode".to_string());
        }
        println!("Server booting on 0.0.0.0:{} [env={}]", cfg.port, cfg.env);
        Ok(())
    }
}

/// Thin Binary Entrypoint: Rust 1.61+ থেকে `fn main() -> ExitCode` সরাসরি return করা যায়!
fn run_with_args(args: &[String]) -> ExitCode {
    match app_core::parse_args(args).and_then(|cfg| app_core::run_server(&cfg)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Fatal startup error: {}", err);
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    run_with_args(&args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_args_succeed() {
        let args = vec!["my_bin".to_string()];
        let cfg = app_core::parse_args(&args).unwrap();
        assert_eq!(cfg.port, 8080);
        assert_eq!(cfg.env, "production");
        assert!(app_core::run_server(&cfg).is_ok());
    }

    #[test]
    fn test_invalid_port_fails() {
        let args = vec!["my_bin".into(), "not_a_port".into()];
        assert!(app_core::parse_args(&args).is_err());
    }

    #[test]
    fn test_privileged_port_in_local_rejected() {
        let args = vec!["my_bin".into(), "80".into(), "local".into()];
        let cfg = app_core::parse_args(&args).unwrap();
        assert!(app_core::run_server(&cfg).is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `std::process::exit(1)` সরাসরি call করলে stack unwind হয় না এবং `Drop` destructors (যেমন file flush,
//    socket close, lock release) চলে না! এর বদলে `fn main() -> ExitCode` বা `Result<(), E>` ব্যবহার করুন।
// 2. একটি package-এ সর্বাধিক ১টি Library crate (`src/lib.rs`) থাকতে পারে, কিন্তু যত খুশি তত Binary crates
//    (`src/main.rs` + `src/bin/*.rs`) থাকতে পারে!
// 3. `[[bin]]` সেকশন দিয়ে `Cargo.toml`-এ binary-র নাম ও path কাস্টমাইজ করা যায়।
