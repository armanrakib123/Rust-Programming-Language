//! # 004: Rustup Toolchain Management (রাস্টআপ টুলচেইন ম্যানেজমেন্ট)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! একই মেশিনে পুরোনো সার্ভিসের জন্য Rust 1.75 এবং নতুন প্রোটোটাইপের জন্য Nightly
//! অথবা WASM/ARM64 cross-compile target চালাতে হতে পারে। `rust-toolchain.toml` দিয়ে
//! পুরো টিমকে একই compiler version-এ পিন করা হয় যাতে "works on my machine" সমস্যা না হয়।
//!
//! ## Exact CLI Commands & `rust-toolchain.toml`
//! ```bash
//! rustup toolchain list                         # ইনস্টল করা টুলচেইন তালিকা
//! rustup toolchain install 1.82.0               # নির্দিষ্ট ভার্সন ইনস্টল
//! rustup default stable                         # গ্লোবাল ডিফল্ট সেট করা
//! rustup override set nightly                   # শুধু বর্তমান ডিরেক্টরির জন্য ওভাররাইড
//! rustup target add wasm32-unknown-unknown      # নতুন কম্পাইলেশন টার্গেট যোগ
//! ```
//!
//! ```toml
//! # প্রোজেক্ট রুটে `rust-toolchain.toml`
//! [toolchain]
//! channel = "1.82.0"
//! components = ["rustfmt", "clippy", "rust-src"]
//! targets = ["x86_64-unknown-linux-musl"]
//! ```

/// Toolchain রেজোলিউশন অর্ডার (কোনটি আগে অগ্রাধিকার পাবে)।
#[derive(Debug, Clone, PartialEq, Eq)]
enum ToolchainSource {
    CliPlusFlag(String),         // যেমন: `cargo +nightly build`
    EnvVarRustupToolchain(String),// `RUSTUP_TOOLCHAIN` env var
    DirectoryOverride(String),   // `rustup override set ...`
    ToolchainFile(String),       // `rust-toolchain.toml`
    GlobalDefault(String),       // `rustup default ...`
}

/// Rustup-এর মতোই precedence অনুযায়ী সক্রিয় টুলচেইন নির্বাচন করে।
fn resolve_toolchain(sources: &[ToolchainSource]) -> Option<&str> {
    // Priority: CLI +toolchain > Env Var > Directory Override > rust-toolchain.toml > Default
    let rank = |s: &ToolchainSource| -> u8 {
        match s {
            ToolchainSource::CliPlusFlag(_) => 1,
            ToolchainSource::EnvVarRustupToolchain(_) => 2,
            ToolchainSource::DirectoryOverride(_) => 3,
            ToolchainSource::ToolchainFile(_) => 4,
            ToolchainSource::GlobalDefault(_) => 5,
        }
    };

    sources
        .iter()
        .min_by_key(|s| rank(s))
        .map(|s| match s {
            ToolchainSource::CliPlusFlag(v)
            | ToolchainSource::EnvVarRustupToolchain(v)
            | ToolchainSource::DirectoryOverride(v)
            | ToolchainSource::ToolchainFile(v)
            | ToolchainSource::GlobalDefault(v) => v.as_str(),
        })
}

fn main() {
    let available = vec![
        ToolchainSource::GlobalDefault(String::from("stable")),
        ToolchainSource::ToolchainFile(String::from("1.82.0")),
        ToolchainSource::CliPlusFlag(String::from("nightly-2025-01-15")),
    ];

    let active = resolve_toolchain(&available).unwrap_or("none");
    println!("Resolved active toolchain: {}", active);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_flag_has_highest_priority() {
        let sources = vec![
            ToolchainSource::GlobalDefault("stable".into()),
            ToolchainSource::ToolchainFile("1.80.0".into()),
            ToolchainSource::CliPlusFlag("nightly".into()),
        ];
        assert_eq!(resolve_toolchain(&sources), Some("nightly"));
    }

    #[test]
    fn test_toolchain_file_beats_global_default() {
        let sources = vec![
            ToolchainSource::GlobalDefault("stable".into()),
            ToolchainSource::ToolchainFile("1.81.0".into()),
        ];
        assert_eq!(resolve_toolchain(&sources), Some("1.81.0"));
    }

    #[test]
    fn test_empty_sources_returns_none() {
        assert_eq!(resolve_toolchain(&[]), None);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Reproducible Builds: প্রোডাকশন রিপোজিটরিতে সবসময় `rust-toolchain.toml` কমিট করে রাখুন।
//    এতে নতুন CI রানার বা নতুন ইঞ্জিনিয়ার repo clone করলেই সঠিক compiler ডাউনলোড হয়ে যায়।
// 2. Pitfall: শুধু `rustup override set` ব্যবহার করলে সেটি শুধু আপনার লোকাল মেশিনের
//    `~/.rustup/settings.toml`-এ সেভ থাকে, Git-এ যায় না। টিমের জন্য `rust-toolchain.toml` ব্যবহার করুন।
