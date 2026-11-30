//! # 009: Cargo Build and Run (কার্গো বিল্ড ও রান প্রোফাইল)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! Debug build (`cargo build`) ও Release build (`cargo build --release`)-এর মধ্যে
//! মেমোরি ও CPU পারফরম্যান্সে ১০x থেকে ১০০x পার্থক্য হতে পারে। Production-এ LTO (Link Time Optimization)
//! এবং panic strategy (`abort` vs `unwind`) কীভাবে কাজ করে তা জানা জরুরি।
//!
//! ## Exact CLI Commands & `Cargo.toml` Profiles
//! ```bash
//! cargo build                     # target/debug/<app> তৈরি করে (দ্রুত কম্পাইল)
//! cargo run -- arg1 arg2          # বিল্ড + রান (`--` এর পর প্রোগ্রামের আর্গুমেন্ট)
//! cargo build --release           # target/release/<app> তৈরি করে (opt-level=3)
//! cargo run --release --bin api   # নির্দিষ্ট বাইনারি release মোডে চালানো
//! ```
//!
//! ```toml
//! [profile.release]
//! opt-level = 3
//! lto = "thin"          # ক্রস-ক্রেট ইনলাইনিং
//! codegen-units = 1     # সর্বোচ্চ অপ্টিমাইজেশন (কম্পাইল সময় কিছুটা বাড়ে)
//! strip = true          # বাইনারি থেকে debug symbols সরিয়ে সাইজ কমানো
//! panic = "abort"       # stack unwinding বন্ধ করে ছোট/দ্রুত বাইনারি
//! ```

use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BuildProfile {
    Dev,
    Release,
}

impl BuildProfile {
    fn output_dir(&self) -> &'static str {
        match self {
            BuildProfile::Dev => "target/debug",
            BuildProfile::Release => "target/release",
        }
    }

    fn debug_assertions_enabled(&self) -> bool {
        // Dev প্রোফাইলে integer overflow ও `debug_assert!` চালু থাকে; Release-এ বন্ধ থাকে।
        matches!(self, BuildProfile::Dev)
    }
}

/// প্রোফাইলের ওপর ভিত্তি করে সিমুলেটেড কম্পাইল-টাইম বনাম রানটাইম ট্রেড-অফ দেখায়।
fn compute_heavy_work(iterations: u64) -> u64 {
    let mut acc: u64 = 0;
    for i in 1..=iterations {
        acc = acc.wrapping_add(i.wrapping_mul(31));
    }
    acc
}

fn main() {
    for profile in [BuildProfile::Dev, BuildProfile::Release] {
        println!(
            "Profile {:?} -> dir: {}, debug_assertions: {}",
            profile,
            profile.output_dir(),
            profile.debug_assertions_enabled()
        );
    }

    let start = Instant::now();
    let res = compute_heavy_work(100_000);
    println!("Computed {} in {:?}", res, start.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_profile_paths_and_assertions() {
        assert_eq!(BuildProfile::Dev.output_dir(), "target/debug");
        assert!(BuildProfile::Dev.debug_assertions_enabled());
        assert_eq!(BuildProfile::Release.output_dir(), "target/release");
        assert!(!BuildProfile::Release.debug_assertions_enabled());
    }

    #[test]
    fn test_heavy_work_deterministic() {
        assert_eq!(compute_heavy_work(0), 0);
        assert_eq!(compute_heavy_work(2), 31 + 62);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Integer Overflow Behavior: Debug মোডে `u8::MAX + 1` করলে প্রোগ্রাম `panic` করে;
//    কিন্তু Release মোডে এটি Two's Complement-এ wrap around (`0`) হয়! তাই অর্থনৈতিক বা নিরাপত্তা
//    হিসাবে সর্বদা `checked_add` / `saturating_add` ব্যবহার করুন।
// 2. Pitfall: `--release` ছাড়া বেঞ্চমার্ক চালালে ভুল ডেটা পাওয়া যায়।
// 3. `lto = "thin"` বনাম `"fat"`: বড় প্রোজেক্টে `"thin"` প্রায় একই পারফরম্যান্স দেয় কিন্তু
//    লিঙ্ক টাইম অনেক কম লাগে।
