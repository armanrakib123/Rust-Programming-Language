//! # 003: Cargo Installation and Configuration (কার্গো ইনস্টলেশন ও কনফিগারেশন)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! বড় কোম্পানিতে internal crate registry (Artifactory/Private Git), custom linker
//! (`mold` বা `lld`), এবং build caching (`sccache`) কনফিগার করতে `~/.cargo/config.toml`
//! এবং প্রোজেক্ট-লেভেল `.cargo/config.toml` অত্যন্ত গুরুত্বপূর্ণ।
//!
//! ## Example `~/.cargo/config.toml`
//! ```toml
//! [build]
//! jobs = 8                     # সমান্তরাল CPU থ্রেড সংখ্যা
//! rustc-wrapper = "sccache"    # ডিস্ট্রিবিউটেড কম্পাইলেশন ক্যাশ
//!
//! [target.x86_64-unknown-linux-gnu]
//! linker = "clang"
//! rustflags = ["-C", "link-arg=-fuse-ld=mold"]
//!
//! [net]
//! git-fetch-with-cli = true    # SSH/Corporate proxy-র জন্য কার্যকর
//! ```
//!
//! ## Exact CLI Commands
//! ```bash
//! cargo --version
//! cargo config get build       # বর্তমান কার্যকর build config দেখা
//! cargo install cargo-watch    # থার্ড-পার্টি সাব-কমান্ড ইনস্টল
//! ```

use std::collections::BTreeMap;

/// `.cargo/config.toml`-এর প্রাসঙ্গিক সেটিংস মডেল করে।
#[derive(Debug, Default)]
struct CargoConfig {
    jobs: Option<u16>,
    linker: Option<String>,
    rustflags: Vec<String>,
    env_vars: BTreeMap<String, String>,
}

impl CargoConfig {
    /// প্রোডাকশন/লার্জ মনোরিপোর জন্য দ্রুত বিল্ড কনফিগারেশন তৈরি করে।
    fn high_performance_preset(cpu_cores: u16) -> Self {
        let mut env_vars = BTreeMap::new();
        env_vars.insert(String::from("RUST_BACKTRACE"), String::from("1"));

        Self {
            jobs: Some(cpu_cores.max(1)),
            linker: Some(String::from("mold")),
            rustflags: vec![String::from("-C"), String::from("target-cpu=native")],
            env_vars,
        }
    }

    /// কনফিগারেশনটি TOML ফরম্যাটে রেন্ডার করে।
    fn to_toml_string(&self) -> String {
        let mut out = String::from("[build]\n");
        if let Some(j) = self.jobs {
            out.push_str(&format!("jobs = {}\n", j));
        }
        if !self.rustflags.is_empty() {
            let flags: Vec<String> = self.rustflags.iter().map(|f| format!("\"{}\"", f)).collect();
            out.push_str(&format!("rustflags = [{}]\n", flags.join(", ")));
        }
        if let Some(ref l) = self.linker {
            out.push_str(&format!("\n[target.x86_64-unknown-linux-gnu]\nlinker = \"{}\"\n", l));
        }
        if !self.env_vars.is_empty() {
            out.push_str("\n[env]\n");
            for (k, v) in &self.env_vars {
                out.push_str(&format!("{} = \"{}\"\n", k, v));
            }
        }
        out
    }
}

fn main() {
    let config = CargoConfig::high_performance_preset(16);
    println!("Generated .cargo/config.toml:\n{}", config.to_toml_string());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero_cores_clamped_to_one() {
        let cfg = CargoConfig::high_performance_preset(0);
        assert_eq!(cfg.jobs, Some(1));
    }

    #[test]
    fn test_toml_output_contains_sections() {
        let cfg = CargoConfig::high_performance_preset(4);
        let toml = cfg.to_toml_string();
        assert!(toml.contains("[build]"));
        assert!(toml.contains("jobs = 4"));
        assert!(toml.contains("linker = \"mold\""));
        assert!(toml.contains("[env]"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Hierarchical Config Precedence: Cargo নিচ থেকে ওপরের দিকে কনফিগ খোঁজে:
//    `<project>/.cargo/config.toml` -> `<parent>/.cargo/config.toml` -> `$CARGO_HOME/config.toml`।
// 2. Build Linker Bottleneck: বড় Rust সার্ভিসে link time কমানোর জন্য `ld`-এর বদলে `lld` বা `mold`
//    ব্যবহার করা ইন্ডাস্ট্রি স্ট্যান্ডার্ড।
// 3. Pitfall: `target-cpu=native` সেট করলে বাইনারি অন্য পুরোনো CPU আর্কিটেকচারে `SIGILL` (Illegal Instruction)
//    সহ ক্র্যাশ করতে পারে—তাই ক্লাউড ডিপ্লয়মেন্টে নির্দিষ্ট baseline (যেমন `x86-64-v3`) বেছে নেওয়া উচিত।
