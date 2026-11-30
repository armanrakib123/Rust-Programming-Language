//! # 013: Rust Project Structure (রাস্ট প্রোজেক্ট স্ট্রাকচার)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! Cargo-র একটি কনভেনশনাল লেআউট রয়েছে (`Convention over Configuration`)।
//! সঠিক জায়গায় `src/`, `tests/`, `benches/`, `examples/`, এবং `build.rs` রাখলে
//! যেকোনো Rust ইঞ্জিনিয়ার কোনো ডকুমেন্টেশন ছাড়াই প্রোজেক্টটি নেভিগেট করতে পারে।
//!
//! ## Standard Cargo Project Layout
//! ```text
//! my_project/
//! ├── Cargo.toml
//! ├── Cargo.lock
//! ├── build.rs             # Pre-compile script (protobuf/C FFI)
//! ├── src/
//! │   ├── lib.rs           # Library root
//! │   ├── main.rs          # Primary binary
//! │   └── bin/             # Extra binaries (`cargo run --bin tool`)
//! │       └── admin_cli.rs
//! ├── tests/               # Integration tests (`tests/api_test.rs`)
//! ├── benches/             # Benchmarks (`cargo bench`)
//! └── examples/            # Runnable examples (`cargo run --example demo`)
//! ```

/// প্রোজেক্টের বিভিন্ন ডিরেক্টরির দায়িত্ব ও তাদের কার্গো কমান্ড ম্যাপ করে।
#[derive(Debug)]
struct DirectoryRole {
    path: &'static str,
    purpose: &'static str,
    cargo_command: &'static str,
}

fn standard_layout() -> Vec<DirectoryRole> {
    vec![
        DirectoryRole {
            path: "src/lib.rs",
            purpose: "Core reusable business logic and public API",
            cargo_command: "cargo test --lib",
        },
        DirectoryRole {
            path: "src/main.rs",
            purpose: "Thin binary entrypoint (CLI parsing, server startup)",
            cargo_command: "cargo run",
        },
        DirectoryRole {
            path: "tests/",
            purpose: "Black-box integration tests using public API",
            cargo_command: "cargo test --test '*'",
        },
        DirectoryRole {
            path: "benches/",
            purpose: "Performance benchmarks (e.g., Criterion)",
            cargo_command: "cargo bench",
        },
        DirectoryRole {
            path: "examples/",
            purpose: "Executable usage demos for crate consumers",
            cargo_command: "cargo run --example basic",
        },
    ]
}

/// প্রোজেক্ট পাথ থেকে এটি কোন ধরনের আর্টিফ্যাক্ট তা নির্ণয় করে।
fn classify_file_role(relative_path: &str) -> &'static str {
    if relative_path == "src/main.rs" || relative_path.starts_with("src/bin/") {
        "Binary Target"
    } else if relative_path == "src/lib.rs" || relative_path.starts_with("src/") {
        "Library Source"
    } else if relative_path.starts_with("tests/") {
        "Integration Test"
    } else if relative_path.starts_with("benches/") {
        "Benchmark"
    } else if relative_path.starts_with("examples/") {
        "Example"
    } else {
        "Metadata / Other"
    }
}

fn main() {
    println!("=== Standard Cargo Layout ===");
    for item in standard_layout() {
        println!("{:<12} | {:<45} | {}", item.path, item.purpose, item.cargo_command);
    }
    println!("Role of src/bin/migrator.rs: {}", classify_file_role("src/bin/migrator.rs"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_classification() {
        assert_eq!(classify_file_role("src/main.rs"), "Binary Target");
        assert_eq!(classify_file_role("src/bin/seed.rs"), "Binary Target");
        assert_eq!(classify_file_role("src/domain/user.rs"), "Library Source");
        assert_eq!(classify_file_role("tests/e2e.rs"), "Integration Test");
        assert_eq!(classify_file_role("benches/hash.rs"), "Benchmark");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `tests/common/mod.rs` Trick: `tests/` ফোল্ডারের প্রতিটি `.rs` ফাইল আলাদা crate হিসেবে
//    কম্পাইল হয়। শেয়ার্ড টেস্ট হেল্পার রাখতে চাইলে `tests/common.rs` না বানিয়ে
//    `tests/common/mod.rs` বানান, যাতে Cargo ওটাকে আলাদা test suite হিসেবে রান না করে!
// 2. Module System: আধুনিক Rust (2018+) এ `foo/mod.rs`-এর চেয়ে `foo.rs` + `foo/bar.rs` প্যাটার্ন
//    বেশি পছন্দ করা হয়, কারণ এডিটরে অনেকগুলো `mod.rs` ট্যাব খোলা থাকলে বিভ্রান্তি হয়।
