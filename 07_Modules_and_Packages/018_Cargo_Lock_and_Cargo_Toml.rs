//! # 018: `Cargo.toml` vs `Cargo.lock` & Build Profiles (`dev`, `release`, LTO)
//!
//! এই ফাইলে `Cargo.toml` (Manifest) ও `Cargo.lock` (Lockfile)-এর ভূমিকা, কখন `Cargo.lock` Git-এ
//! commit করতে হয়, এবং Production `release` profile optimization flags আলোচনা করা হয়েছে।
//!
//! ## `Cargo.toml` vs `Cargo.lock`:
//! | বৈশিষ্ট্য          | `Cargo.toml`                          | `Cargo.lock`                              |
//! |--------------------|---------------------------------------|-------------------------------------------|
//! | লেখক কে?           | ডেভেলপার হাতে লেখেন                   | Cargo স্বয়ংক্রিয়ভাবে generate করে         |
//! | কী থাকে?           | SemVer ranges (`"1.0"`, `^2.1`)       | Exact resolved versions + SHA256 checksum |
//! | Git commit policy  | **সর্বদা commit করুন**                | **Binary/Service**: Commit করুন। **Library**: সাধারণত `.gitignore` (বা আধুনিক Rust-এ policy অনুযায়ী)। |
//!
//! ## Production Release Profile (`Cargo.toml`-এ যোগ করুন):
//! ```toml
//! [profile.release]
//! opt-level = 3       # সর্বাধিক speed optimization
//! lto = "thin"        # Link-Time Optimization (cross-crate inlining -> 10-20% faster!)
//! codegen-units = 1   # ভালো optimization-এর জন্য single codegen unit (compile একটু ধীর হয়)
//! panic = "abort"     # Unwinding tables বাদ দেয় -> ছোট binary + দ্রুত panic handling
//! strip = "symbols"   # Debug symbols সরিয়ে Docker image size নাটকীয়ভাবে কমায়
//! ```
//!
//! ## Docker / CI-তে Reproducible Build Command:
//! - `cargo build --release --locked` (`Cargo.lock` পুরনো বা mismatch হলে build fail করবে, চুপিচুপি update করবে না!)

pub mod release_checklist {
    #[derive(Debug)]
    pub struct BuildProfile {
        pub name: &'static str,
        pub opt_level: u8,
        pub debug_info: bool,
        pub lto: bool,
    }

    pub fn recommend_for_env(env: &str) -> BuildProfile {
        match env {
            "production" => BuildProfile {
                name: "release",
                opt_level: 3,
                debug_info: false,
                lto: true,
            },
            "profiling" => BuildProfile {
                // Production speed + flamegraph-এর জন্য debug symbols!
                name: "release-with-debug",
                opt_level: 3,
                debug_info: true,
                lto: true,
            },
            _ => BuildProfile {
                name: "dev",
                opt_level: 0,
                debug_info: true,
                lto: false,
            },
        }
    }
}

fn main() {
    for env in ["local", "profiling", "production"] {
        println!("{:<12} -> {:?}", env, release_checklist::recommend_for_env(env));
    }
}

#[cfg(test)]
mod tests {
    use super::release_checklist::*;

    #[test]
    fn test_production_profile_has_max_opt_and_lto() {
        let p = recommend_for_env("production");
        assert_eq!(p.opt_level, 3);
        assert!(p.lto);
    }

    #[test]
    fn test_profiling_keeps_debug_info() {
        let p = recommend_for_env("profiling");
        assert_eq!(p.opt_level, 3);
        assert!(p.debug_info);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Docker/CI pipeline-এ সবসময় `cargo build --release --locked` বা `--frozen` ব্যবহার করুন; এতে
//    supply-chain reproducibility নিশ্চিত হয় (আজ আর ৬ মাস পর ঠিক একই binary তৈরি হবে)।
// 2. Production microservice-এ `Cargo.lock` অবশ্যই Git-এ রাখুন। কিন্তু pure Library crate-এ
//    `Cargo.lock` ignore করা হয় যাতে downstream users নতুন patch versions (`cargo update`) পায়।
// 3. Benchmark বা Latency test কখনো `cargo run` (debug mode, `opt-level=0`)-এ করবেন না!
//    Debug mode-এ bounds checks ও unoptimized iterators 10x–50x ধীর হতে পারে; সবসময় `--release` দিন।
