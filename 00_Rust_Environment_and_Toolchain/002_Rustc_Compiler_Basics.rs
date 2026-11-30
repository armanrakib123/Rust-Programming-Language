//! # 002: Rustc Compiler Basics (রাস্ট কম্পাইলারের মৌলিক ধারণা)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! `rustc` শুধু কোড কম্পাইল করে না; এটি Borrow Checking, Monomorphization,
//! LLVM IR জেনারেশন, এবং Aggressive Optimization করে Zero-cost abstraction নিশ্চিত করে।
//!
//! ## Exact CLI Commands
//! ```bash
//! # সাধারণ কম্পাইলেশন (Debug binary তৈরি করে):
//! rustc main.rs
//!
//! # অপ্টিমাইজড Release বাইনারি তৈরি:
//! rustc -O main.rs          # -C opt-level=3 এর সমতুল্য
//!
//! # অপ্টিমাইজেশনের ধাপ ও LLVM IR দেখা:
//! rustc --emit=llvm-ir -O main.rs
//!
//! # ইউনিট টেস্টসহ কম্পাইল করা:
//! rustc --test main.rs -o test_runner && ./test_runner
//!
//! # সব ওয়ার্নিংকে এরর হিসেবে ধরা (Production CI standard):
//! rustc -D warnings main.rs
//! ```
//!
//! ## Compilation Pipeline
//! `Source (.rs)` -> `Lexer/Parser (AST)` -> `HIR` -> `MIR (Borrow Checker)` -> `LLVM IR` -> `Machine Code`

/// কম্পাইলারের প্রতিটি অপ্টিমাইজেশন লেভেল এবং তার ট্রেড-অফ।
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OptLevel {
    Zero, // -C opt-level=0 (দ্রুত কম্পাইল, ডিবাগিং সহজ)
    Two,  // -C opt-level=2 (ব্যালেন্সড)
    Three,// -C opt-level=3 (সর্বোচ্চ স্পিড, Release default)
    Size, // -C opt-level=s / z (Embedded/WASM-এর জন্য ছোট বাইনারি)
}

/// একটি `rustc` কমান্ডের কনফিগারেশন রিপ্রেজেন্ট করে।
#[derive(Debug)]
struct RustcInvocation {
    source_file: String,
    edition: u16,
    opt_level: OptLevel,
    deny_warnings: bool,
    emit_tests: bool,
}

impl RustcInvocation {
    fn new(source_file: &str) -> Self {
        Self {
            source_file: source_file.to_string(),
            edition: 2021,
            opt_level: OptLevel::Zero,
            deny_warnings: false,
            emit_tests: false,
        }
    }

    /// CLI আর্গুমেন্টের তালিকা তৈরি করে।
    fn build_cli_args(&self) -> Vec<String> {
        let mut args = vec![
            String::from("rustc"),
            format!("--edition={}", self.edition),
        ];

        let opt_flag = match self.opt_level {
            OptLevel::Zero => "-C opt-level=0",
            OptLevel::Two => "-C opt-level=2",
            OptLevel::Three => "-C opt-level=3",
            OptLevel::Size => "-C opt-level=z",
        };
        args.push(opt_flag.to_string());

        if self.deny_warnings {
            args.push(String::from("-D warnings"));
        }
        if self.emit_tests {
            args.push(String::from("--test"));
        }
        args.push(self.source_file.clone());
        args
    }
}

/// Zero-cost abstraction ডেমো: Compiler loop-কে constant-এ নামিয়ে আনতে পারে (Inlining/LLVM)।
#[inline(always)]
fn sum_of_squares(limit: u64) -> u64 {
    (1..=limit).map(|x| x * x).sum()
}

fn main() {
    let mut prod_build = RustcInvocation::new("service.rs");
    prod_build.opt_level = OptLevel::Three;
    prod_build.deny_warnings = true;

    println!("Production rustc command: {}", prod_build.build_cli_args().join(" "));
    println!("Sum of squares (1..=5): {}", sum_of_squares(5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_args_generation() {
        let mut cmd = RustcInvocation::new("app.rs");
        cmd.emit_tests = true;
        cmd.opt_level = OptLevel::Two;
        let joined = cmd.build_cli_args().join(" ");
        assert!(joined.contains("--edition=2021"));
        assert!(joined.contains("-C opt-level=2"));
        assert!(joined.contains("--test"));
        assert!(joined.ends_with("app.rs"));
    }

    #[test]
    fn test_sum_of_squares_edge_cases() {
        assert_eq!(sum_of_squares(0), 0);
        assert_eq!(sum_of_squares(1), 1);
        assert_eq!(sum_of_squares(3), 1 + 4 + 9);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. MIR (Mid-level Intermediate Representation): ইন্টারভিউয়ে জিজ্ঞাসা করলে বলবেন,
//    Rust-এর Borrow Checker AST বা LLVM IR-এর ওপর নয়, বরং MIR-এর ওপর কাজ করে।
// 2. Pitfall: Debug build (`opt-level=0`)-এ পারফরম্যান্স মাপা উচিত নয়; iterator/generics
//    release mode (`-O`)-এ সম্পূর্ণ inline হয়ে C/C++-এর সমান স্পিড দেয়।
// 3. Monomorphization: Generic ফাংশন প্রতিটা concrete type-এর জন্য আলাদা মেশিন কোড তৈরি করে,
//    ফলে রানটাইম দ্রুত হয় কিন্তু binary size বাড়তে পারে (Code Bloat)।
