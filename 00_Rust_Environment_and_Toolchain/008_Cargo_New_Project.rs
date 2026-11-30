//! # 008: Cargo New Project (কার্গো দিয়ে নতুন প্রোজেক্ট তৈরি)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! নতুন মাইক্রোসার্ভিস বা শেয়ার্ড লাইব্রেরি শুরু করার সময় Binary crate (`--bin`) বনাম
//! Library crate (`--lib`)-এর পার্থক্য জানা অত্যন্ত জরুরি। বড় সিস্টেমে লজিক থাকে `lib.rs`-এ
//! এবং পাতলা এন্ট্রিপয়েন্ট থাকে `main.rs`-এ যাতে সবকিছু সহজে টেস্ট ও রিইউজ করা যায়।
//!
//! ## Exact CLI Commands
//! ```bash
//! cargo new my_service              # ডিফল্ট: Binary crate (src/main.rs সহ)
//! cargo new my_core --lib           # Library crate (src/lib.rs সহ)
//! cargo init                        # বিদ্যমান ডিরেক্টরিকে Cargo প্রোজেক্টে রূপান্তর
//! cargo new app --edition 2021 --vcs git
//! ```
//!
//! ## Generated `Cargo.toml`
//! ```toml
//! [package]
//! name = "my_service"
//! version = "0.1.0"
//! edition = "2021"
//!
//! [dependencies]
//! ```

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CrateKind {
    Binary,
    Library,
}

#[derive(Debug)]
struct ProjectScaffold {
    package_name: String,
    kind: CrateKind,
    edition: u16,
}

impl ProjectScaffold {
    /// Crate নাম validate করে (Cargo-র নিয়ম: lowercase, digits, `-` বা `_`)।
    fn new(name: &str, kind: CrateKind) -> Result<Self, &'static str> {
        if name.is_empty() {
            return Err("Package name cannot be empty");
        }
        let valid = name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-');
        if !valid {
            return Err("Package name must contain only lowercase ASCII, digits, '-', or '_'");
        }
        Ok(Self {
            package_name: name.to_string(),
            kind,
            edition: 2021,
        })
    }

    /// তৈরি হওয়া ফাইলের তালিকা রিটার্ন করে।
    fn expected_files(&self) -> Vec<&'static str> {
        let entry = match self.kind {
            CrateKind::Binary => "src/main.rs",
            CrateKind::Library => "src/lib.rs",
        };
        vec!["Cargo.toml", ".gitignore", entry]
    }
}

fn main() {
    let bin = ProjectScaffold::new("payment_gateway", CrateKind::Binary).unwrap();
    let lib = ProjectScaffold::new("payment_core", CrateKind::Library).unwrap();

    println!("Binary project ({}, edition {}): {:?}", bin.package_name, bin.edition, bin.expected_files());
    println!("Library project ({}, edition {}): {:?}", lib.package_name, lib.edition, lib.expected_files());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_and_invalid_package_names() {
        assert!(ProjectScaffold::new("my-crate_1", CrateKind::Binary).is_ok());
        assert!(ProjectScaffold::new("", CrateKind::Binary).is_err());
        assert!(ProjectScaffold::new("MyCrate", CrateKind::Library).is_err());
    }

    #[test]
    fn test_scaffold_entry_point() {
        let lib = ProjectScaffold::new("algo_lib", CrateKind::Library).unwrap();
        assert!(lib.expected_files().contains(&"src/lib.rs"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Best Practice: একটি প্রোজেক্টে একই সাথে `src/lib.rs` ও `src/main.rs` উভয়ই রাখা যায়।
//    তখন `tests/` ডিরেক্টরির integration tests সহজেই `lib.rs`-এর public API টেস্ট করতে পারে।
// 2. Pitfall: Crate-এর নামে হাইফেন (`my-lib`) দিলে `Cargo.toml`-এ তা ঠিক থাকলেও Rust কোডে
//    import করার সময় আন্ডারস্কোর (`use my_lib::...`) ব্যবহার করতে হয়।
