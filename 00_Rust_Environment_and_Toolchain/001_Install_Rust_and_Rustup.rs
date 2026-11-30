//! # 001: Install Rust and Rustup (রাস্ট এবং রাস্টআপ ইনস্টলেশন)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! বড় Production কোডবেসে (যেমন Google-এর Fuchsia বা Android-এর Rust কম্পোনেন্ট)
//! সব ডেভেলপার যাতে একই Compiler version, target triple, এবং toolchain ব্যবহার করে,
//! সেজন্য `rustup` হলো Standard Toolchain Installer ও Version Manager।
//!
//! ## Exact CLI Commands (Linux/macOS & Windows)
//! ```bash
//! # Linux / macOS-এ rustup ইনস্টল করা:
//! curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
//!
//! # Windows-এ winget বা rustup-init.exe দিয়ে ইনস্টল করা:
//! winget install Rustlang.Rustup
//!
//! # ইনস্টলেশন ভেরিফাই করা:
//! rustup --version
//! rustc --version
//! cargo --version
//!
//! # PATH রিফ্রেশ ও সর্বশেষ আপডেট নেওয়া:
//! source "$HOME/.cargo/env"
//! rustup update
//! ```
//!
//! ## Core Concepts
//! - `rustup`: Toolchain manager (একাধিক Rust version ও cross-compilation target ম্যানেজ করে)।
//! - `rustc`: Rust Compiler (`.rs` থেকে binary/library তৈরি করে)।
//! - `cargo`: Package Manager & Build System।
//! - `~/.cargo/bin`: যেখানে `rustc`, `cargo`, `rustup` বাইনারিগুলো থাকে।

use std::collections::HashMap;

/// একটি Rustup ইনস্টলেশন এনভায়রনমেন্টের স্টেট মডেল করে।
#[derive(Debug, Clone, PartialEq, Eq)]
struct RustupEnvironment {
    rustup_home: String,
    cargo_home: String,
    active_toolchain: String,
    installed_components: Vec<String>,
}

impl RustupEnvironment {
    /// ডিফল্ট প্রোডাকশন এনভায়রনমেন্ট তৈরি করে।
    fn new(home_dir: &str) -> Self {
        Self {
            rustup_home: format!("{}/.rustup", home_dir),
            cargo_home: format!("{}/.cargo", home_dir),
            active_toolchain: String::from("stable-x86_64-unknown-linux-gnu"),
            installed_components: vec![
                String::from("rustc"),
                String::from("cargo"),
                String::from("rust-std"),
                String::from("rustfmt"),
                String::from("clippy"),
            ],
        }
    }

    /// নতুন কম্পোনেন্ট ইনস্টল করে (ডুপ্লিকেট বাদ দিয়ে)।
    fn add_component(&mut self, component: &str) -> bool {
        // আগে থেকেই থাকলে পুনরায় যোগ করার দরকার নেই
        if self.installed_components.iter().any(|c| c == component) {
            return false;
        }
        self.installed_components.push(component.to_string());
        true
    }

    /// হেলথ চেক: core tools (`rustc`, `cargo`) উপস্থিত আছে কি না যাচাই করে।
    fn verify_installation(&self) -> Result<&'static str, String> {
        let required = ["rustc", "cargo", "rust-std"];
        for tool in required {
            if !self.installed_components.iter().any(|c| c == tool) {
                return Err(format!("Missing core component: {}", tool));
            }
        }
        Ok("Rustup environment is healthy and ready for production!")
    }
}

/// বর্তমান সিস্টেমের গুরুত্বপূর্ণ Environment Variables সংগ্রহ করে।
fn inspect_toolchain_env() -> HashMap<&'static str, String> {
    let mut env_map = HashMap::new();
    for key in ["RUSTUP_HOME", "CARGO_HOME", "PATH"] {
        let val = std::env::var(key).unwrap_or_else(|_| String::from("<not explicitly set>"));
        env_map.insert(key, val);
    }
    env_map
}

fn main() {
    let mut env = RustupEnvironment::new("/home/engineer");
    println!("Active Toolchain: {}", env.active_toolchain);
    println!("CARGO_HOME: {}", env.cargo_home);

    // অতিরিক্ত কম্পোনেন্ট হিসেবে rust-src যোগ করা (IDE/rust-analyzer-এর জন্য জরুরি)
    let added = env.add_component("rust-src");
    println!("Added rust-src: {}", added);

    match env.verify_installation() {
        Ok(msg) => println!("Status: {}", msg),
        Err(err) => eprintln!("Error: {}", err),
    }

    let host_env = inspect_toolchain_env();
    println!("Host PATH present: {}", host_env.contains_key("PATH"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_env_is_healthy() {
        let env = RustupEnvironment::new("/tmp/user");
        assert!(env.verify_installation().is_ok());
    }

    #[test]
    fn test_duplicate_component_not_added() {
        let mut env = RustupEnvironment::new("/tmp/user");
        assert!(!env.add_component("rustc"));
        assert!(env.add_component("llvm-tools-preview"));
    }

    #[test]
    fn test_missing_core_component_fails_verification() {
        let env = RustupEnvironment {
            rustup_home: String::from("/r"),
            cargo_home: String::from("/c"),
            active_toolchain: String::from("stable"),
            installed_components: vec![String::from("rustc")],
        };
        assert!(env.verify_installation().is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Pitfall: OS package manager (যেমন `apt install rustc`) দিয়ে পুরোনো Rust ইনস্টল করলে
//    `rustup` থাকে না এবং নতুন crate বা Edition 2021/2024 ফিচার কাজ করে না। সর্বদা `rustup` ব্যবহার করুন।
// 2. Tip: CI/CD Docker image-এ `rust:slim` বা `rustup-init -y --profile minimal` ব্যবহার করলে
//    ইমেজ সাইজ অনেক কমে এবং build pipeline দ্রুত হয়।
// 3. Windows-এ MSVC ABI (`x86_64-pc-windows-msvc`) ব্যবহারের জন্য Visual Studio C++ Build Tools থাকা আবশ্যক।
