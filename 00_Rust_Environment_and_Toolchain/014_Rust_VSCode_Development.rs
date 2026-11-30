//! # 014: Rust VS Code Development (ভিএস কোডে রাস্ট ডেভেলপমেন্ট সেটআপ)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! সঠিক IDE সেটআপ ছাড়া Rust-এর Borrow Checker ও Lifetime এরর বোঝা ধীর হয়ে যায়।
//! VS Code-এ `rust-analyzer` + `CodeLLDB` + `Even Better TOML` + `Error Lens`
//! কম্বিনেশন ডেভেলপমেন্ট স্পিড দ্বিগুণ করে।
//!
//! ## Recommended `.vscode/extensions.json` & `.vscode/settings.json`
//! ```json
//! // .vscode/extensions.json
//! {
//!   "recommendations": [
//!     "rust-lang.rust-analyzer",
//!     "vadimcn.vscode-lldb",
//!     "tamasfe.even-better-toml",
//!     "usernamehw.errorlens"
//!   ]
//! }
//! ```
//! ```json
//! // .vscode/settings.json
//! {
//!   "editor.formatOnSave": true,
//!   "[rust]": { "editor.defaultFormatter": "rust-lang.rust-analyzer" },
//!   "rust-analyzer.check.command": "clippy",
//!   "rust-analyzer.inlayHints.chainingHints.enable": true
//! }
//! ```

/// VS Code এক্সটেনশন প্রোফাইল ও তার কাজ মডেল করে।
#[derive(Debug)]
struct IdePlugin {
    id: &'static str,
    role: &'static str,
    essential: bool,
}

fn recommended_plugins() -> Vec<IdePlugin> {
    vec![
        IdePlugin {
            id: "rust-lang.rust-analyzer",
            role: "LSP server: type inference hints, autocomplete, goto definition",
            essential: true,
        },
        IdePlugin {
            id: "vadimcn.vscode-lldb",
            role: "Native debugger for breakpoints, watch variables, stack inspection",
            essential: true,
        },
        IdePlugin {
            id: "tamasfe.even-better-toml",
            role: "Cargo.toml syntax validation and crate version lens",
            essential: false,
        },
        IdePlugin {
            id: "usernamehw.errorlens",
            role: "Inline compiler error and clippy warning display",
            essential: false,
        },
    ]
}

fn validate_settings(format_on_save: bool, check_command: &str) -> Vec<&'static str> {
    let mut tips = Vec::new();
    if !format_on_save {
        tips.push("Enable editor.formatOnSave to avoid CI rustfmt failures.");
    }
    if check_command != "clippy" {
        tips.push("Set rust-analyzer.check.command = \"clippy\" for proactive lints.");
    }
    tips
}

fn main() {
    for p in recommended_plugins() {
        let tag = if p.essential { "CORE" } else { "NICE-TO-HAVE" };
        println!("[{}] {} -> {}", tag, p.id, p.role);
    }
    let tips = validate_settings(true, "clippy");
    println!("Config issues found: {}", tips.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_essential_plugins_present() {
        let plugins = recommended_plugins();
        assert!(plugins.iter().any(|p| p.id == "rust-lang.rust-analyzer" && p.essential));
        assert!(plugins.iter().any(|p| p.id == "vadimcn.vscode-lldb" && p.essential));
    }

    #[test]
    fn test_settings_validation() {
        assert!(validate_settings(true, "clippy").is_empty());
        assert_eq!(validate_settings(false, "check").len(), 2);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Inlay Hints: Rust-এ `.iter().map(...).collect()` চেইন পড়ার সময় `rust-analyzer`-এর
//    Chaining & Type Inlay Hints ইন্টারমিডিয়েট টাইপগুলো দেখিয়ে দেয়—যা ডিবাগিং সহজ করে।
// 2. Pitfall: পুরোনো `rust-lang.rust` (RLS) এক্সটেনশন deprecated; সর্বদা `rust-analyzer` ব্যবহার করুন।
// 3. `rust-analyzer.check.command = "clippy"`: সেভ করার সাথে সাথেই Clippy চালায়, ফলে
//    PR খোলার আগেই অ্যান্টি-প্যাটার্ন ধরা পড়ে।
