//! # 006: Rustfmt Code Formatting (রাস্টএফএমটি কোড ফরম্যাটিং)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! কোড রিভিউতে "brace কোথায় হবে" বা "indentation ২ নাকি ৪ স্পেস"—এসব নিয়ে সময় নষ্ট
//! বন্ধ করতে `rustfmt` পুরো ইন্ডাস্ট্রিতে একক স্ট্যান্ডার্ড। CI-তে `--check` পাস না করলে PR মার্জ হয় না।
//!
//! ## Exact CLI Commands & `rustfmt.toml`
//! ```bash
//! cargo fmt                       # প্রোজেক্টের সব ফাইল ফরম্যাট করা
//! cargo fmt -- --check            # পরিবর্তন না করেই ফরম্যাটিং সঠিক আছে কি না যাচাই (CI)
//! rustfmt src/main.rs             # একক ফাইল ফরম্যাট করা
//! ```
//!
//! ```toml
//! # প্রোজেক্ট রুটে `rustfmt.toml`
//! edition = "2021"
//! max_width = 100
//! tab_spaces = 4
//! newline_style = "Unix"
//! ```

/// `rustfmt`-এর মতো একটি সরল লাইন-ওয়াইডথ ও ট্রেইলিং-হোয়াইটস্পেস চেকার মডেল।
#[derive(Debug)]
struct FormatConfig {
    max_width: usize,
    tab_spaces: usize,
    enforce_trailing_newline: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum FormatViolation {
    TrailingWhitespace { line: usize },
    LineTooLong { line: usize, len: usize, max: usize },
    ContainsTabs { line: usize },
    MissingFinalNewline,
}

fn check_formatting(source: &str, cfg: &FormatConfig) -> Vec<FormatViolation> {
    let mut violations = Vec::new();

    for (idx, line) in source.lines().enumerate() {
        let line_no = idx + 1;
        if line.ends_with(' ') || line.ends_with('\t') {
            violations.push(FormatViolation::TrailingWhitespace { line: line_no });
        }
        if line.contains('\t') {
            violations.push(FormatViolation::ContainsTabs { line: line_no });
        }
        // ইউনিকোড ক্যারেক্টার গণনার জন্য `chars().count()` ব্যবহার করা নিরাপদ
        let char_len = line.chars().count();
        if char_len > cfg.max_width {
            violations.push(FormatViolation::LineTooLong {
                line: line_no,
                len: char_len,
                max: cfg.max_width,
            });
        }
    }

    if cfg.enforce_trailing_newline && !source.is_empty() && !source.ends_with('\n') {
        violations.push(FormatViolation::MissingFinalNewline);
    }
    violations
}

fn main() {
    let cfg = FormatConfig {
        max_width: 100,
        tab_spaces: 4,
        enforce_trailing_newline: true,
    };

    let clean_code = "fn greet() {\n    println!(\"Hello!\");\n}\n";
    let dirty_code = "fn bad() {\t\n    let x = 1;   \n}";

    println!("Configured tab spaces: {}", cfg.tab_spaces);
    println!("Clean violations: {:?}", check_formatting(clean_code, &cfg));
    println!("Dirty violations: {:?}", check_formatting(dirty_code, &cfg));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clean_code_passes() {
        let cfg = FormatConfig {
            max_width: 80,
            tab_spaces: 4,
            enforce_trailing_newline: true,
        };
        assert!(check_formatting("fn main() {}\n", &cfg).is_empty());
    }

    #[test]
    fn test_detects_trailing_space_and_tabs() {
        let cfg = FormatConfig {
            max_width: 20,
            tab_spaces: 4,
            enforce_trailing_newline: true,
        };
        let v = check_formatting("\tlet a = 1; ", &cfg);
        assert!(v.contains(&FormatViolation::ContainsTabs { line: 1 }));
        assert!(v.contains(&FormatViolation::TrailingWhitespace { line: 1 }));
        assert!(v.contains(&FormatViolation::MissingFinalNewline));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. CI Gate: GitHub Actions বা Google Critique-এ `cargo fmt --all -- --check` রাখা বাধ্যতামূলক।
// 2. Skip attribute: কোনো ম্যাট্রিক্স বা কাস্টম ASCII টেবিল ফরম্যাটিং বাঁচাতে `#[rustfmt::skip]`
//    ব্যবহার করা যায়, তবে তা খুব সীমিত ক্ষেত্রেই করা উচিত।
// 3. `rustfmt.toml`-এর অনেক অপশন (যেমন `imports_granularity`) শুধু Nightly-তে কাজ করে।
