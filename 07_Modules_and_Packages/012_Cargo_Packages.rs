//! # 012: Cargo Packages (Package vs Crate, Editions & Standard Directory Layout)
//!
//! এই ফাইলে **Package** এবং **Crate**-এর মধ্যকার পার্থক্য, Cargo Package-এর standard folder conventions
//! এবং `Cargo.toml` metadata আলোচনা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - Interview-এ প্রায়ই জিজ্ঞাসা করা হয়: "Package এবং Crate-এর মধ্যে পার্থক্য কী?"
//! - উত্তর: **Crate** হলো compilation-এর ক্ষুদ্রতম একক (either binary or library)। আর **Package** হলো
//!   `Cargo.toml` দ্বারা পরিচালিত এক বা একাধিক crate-এর bundle!
//!
//! ## Cargo Package Standard Conventions (Zero-config layout):
//! ```text
//! my_package/
//! ├── Cargo.toml          <-- Package manifest
//! ├── Cargo.lock          <-- Exact dependency versions (binary-তে commit করা বাধ্যতামূলক)
//! ├── src/
//! │   ├── lib.rs          <-- (0 বা 1টি) Library Crate
//! │   ├── main.rs         <-- (0 বা 1টি) Default Binary Crate
//! │   └── bin/            <-- (যত খুশি) Additional Binary Crates
//! ├── tests/              <-- Integration Tests (প্রতিটি ফাইল আলাদা crate হিসেবে compile হয়)
//! ├── benches/            <-- Benchmarks (`cargo bench`)
//! └── examples/           <-- Runnable Examples (`cargo run --example demo`)
//! ```
//!
//! ## Cargo Package Rules:
//! - একটি Package-এ অন্তত **১টি crate** থাকতে হবে (lib অথবা bin)।
//! - সর্বাধিক **১টি library crate** থাকতে পারবে।
//! - **যত খুশি তত binary crate** থাকতে পারবে।

pub mod package_manifest {
    #[derive(Debug, PartialEq)]
    pub struct PackageInfo {
        pub name: &'static str,
        pub version: &'static str,
        pub edition: u16,
        pub has_lib: bool,
        pub bin_count: usize,
    }

    impl PackageInfo {
        /// Cargo Package-এর বৈধতা যাচাই করে
        pub fn validate(&self) -> Result<(), &'static str> {
            if self.name.is_empty() {
                return Err("Package name cannot be empty");
            }
            if !self.has_lib && self.bin_count == 0 {
                return Err("A Cargo package must contain at least one lib or bin crate");
            }
            if ![2015, 2018, 2021, 2024].contains(&self.edition) {
                return Err("Unsupported Rust edition");
            }
            Ok(())
        }
    }
}

fn main() {
    let pkg = package_manifest::PackageInfo {
        name: "order_engine",
        version: "0.2.1",
        edition: 2021,
        has_lib: true,
        bin_count: 2,
    };

    match pkg.validate() {
        Ok(()) => println!("Valid Cargo Package: {:?}", pkg),
        Err(e) => eprintln!("Invalid Package: {}", e),
    }

    // Standard Cargo commands যা প্রতিদিন Production-এ ব্যবহৃত হয়:
    let commands = [
        ("cargo check", "দ্রুত type/borrow checking (binary তৈরি না করেই)"),
        ("cargo clippy -- -D warnings", "Linter check—CI-তে warnings-কে error হিসেবে ধরে"),
        ("cargo test", "Unit + Integration + Doc tests সব চালায়"),
        ("cargo doc --open", "স্থানীয় HTML documentation তৈরি ও ওপেন করে"),
    ];
    println!("\nEssential Cargo Workflow:");
    for (cmd, desc) in commands {
        println!("  {:<30} -> {}", cmd, desc);
    }
}

#[cfg(test)]
mod tests {
    use super::package_manifest::PackageInfo;

    #[test]
    fn test_package_must_have_at_least_one_crate() {
        let empty_pkg = PackageInfo {
            name: "ghost",
            version: "0.1.0",
            edition: 2021,
            has_lib: false,
            bin_count: 0,
        };
        assert!(empty_pkg.validate().is_err());
    }

    #[test]
    fn test_valid_package() {
        let valid = PackageInfo {
            name: "api_gw",
            version: "1.0.0",
            edition: 2021,
            has_lib: true,
            bin_count: 1,
        };
        assert!(valid.validate().is_ok());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Rust **Editions** (2015, 2018, 2021, 2024) কখনো ecosystem split করে না! একটি 2021 edition-এর
//    crate নির্বিঘ্নে 2018 edition-এর dependency ব্যবহার করতে পারে।
// 2. `tests/` ডিরেক্টরির প্রতিটি `.rs` ফাইল আলাদা binary crate হিসেবে compile হয়; তাই common test
//    helper রাখতে চাইলে `tests/common/mod.rs` ফাইল বানান (সরাসরি `tests/common.rs` বানালে Cargo
//    সেটিকেও test suite মনে করবে!)।
// 3. `cargo check` সবসময় `cargo build`-এর চেয়ে অনেক দ্রুত, কারণ এটি codegen (LLVM machine code) ধাপ এড়িয়ে যায়।
