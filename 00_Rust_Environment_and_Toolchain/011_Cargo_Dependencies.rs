//! # 011: Cargo Dependencies (কার্গো ডিপেন্ডেন্সি ম্যানেজমেন্ট)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! সাপ্লাই-চেইন সিকিউরিটি, reproducible build (`Cargo.lock`), SemVer (Semantic Versioning),
//! এবং Feature Flags (`default-features = false`) ছাড়া এন্টারপ্রাইজ সিস্টেম পরিচালনা অসম্ভব।
//!
//! ## Example `Cargo.toml` & Exact CLI Commands
//! ```toml
//! [dependencies]
//! serde = { version = "1.0", features = ["derive"] }
//! tokio = { version = "1.40", default-features = false, features = ["rt-multi-thread", "macros"] }
//! my_local_crate = { path = "../my_local_crate" }
//!
//! [dev-dependencies]        # শুধু টেস্ট ও বেঞ্চমার্কের জন্য (production binary-তে যায় না)
//! criterion = "0.5"
//!
//! [build-dependencies]      # build.rs স্ক্রিপ্টের জন্য
//! prost-build = "0.13"
//! ```
//! ```bash
//! cargo add serde --features derive   # Cargo.toml-এ নিরাপদে crate যোগ করা
//! cargo update                        # Cargo.lock আপডেট করা (SemVer অনুযায়ী)
//! cargo tree                          # সম্পূর্ণ ডিপেন্ডেন্সি গ্রাফ দেখা
//! ```

/// SemVer (Major.Minor.Patch) কম্প্যাটিবিলিটি যাচাই করার সরল মডেল।
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SemVer {
    major: u32,
    minor: u32,
    patch: u32,
}

impl SemVer {
    /// Caret requirement (`^1.2.3`) মেনে চলে কি না তা পরীক্ষা করে (Cargo-র ডিফল্ট নিয়ম)।
    fn is_caret_compatible_with(&self, required: &SemVer) -> bool {
        if required.major > 0 {
            self.major == required.major
                && (self.minor > required.minor
                    || (self.minor == required.minor && self.patch >= required.patch))
        } else if required.minor > 0 {
            // 0.x.y ক্ষেত্রে minor version breaking পরিবর্তন করতে পারে!
            self.major == 0 && self.minor == required.minor && self.patch >= required.patch
        } else {
            // 0.0.x ক্ষেত্রে প্রতিটা patch-ই breaking হতে পারে
            self.major == 0 && self.minor == 0 && self.patch == required.patch
        }
    }
}

fn main() {
    let req = SemVer { major: 1, minor: 2, patch: 0 };
    let candidate_ok = SemVer { major: 1, minor: 5, patch: 2 };
    let candidate_breaking = SemVer { major: 2, minor: 0, patch: 0 };

    println!("^1.2.0 accepts 1.5.2? {}", candidate_ok.is_caret_compatible_with(&req));
    println!("^1.2.0 accepts 2.0.0? {}", candidate_breaking.is_caret_compatible_with(&req));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semver_major_nonzero() {
        let req = SemVer { major: 1, minor: 2, patch: 3 };
        assert!(SemVer { major: 1, minor: 2, patch: 3 }.is_caret_compatible_with(&req));
        assert!(SemVer { major: 1, minor: 9, patch: 0 }.is_caret_compatible_with(&req));
        assert!(!SemVer { major: 2, minor: 0, patch: 0 }.is_caret_compatible_with(&req));
    }

    #[test]
    fn test_semver_zero_major_rules() {
        let req = SemVer { major: 0, minor: 2, patch: 1 };
        assert!(SemVer { major: 0, minor: 2, patch: 5 }.is_caret_compatible_with(&req));
        assert!(!SemVer { major: 0, minor: 3, patch: 0 }.is_caret_compatible_with(&req));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `Cargo.lock` Commit Policy:
//    - Binary / Application repo-তে `Cargo.lock` অবশ্যই Git-এ commit করতে হবে (reproducible builds)।
//    - Library crate-এ আগে commit না করার পরামর্শ দেওয়া হতো, তবে আধুনিক প্র্যাকটিসে CI stability-র জন্য
//      অনেক লাইব্রেরিও commit করে।
// 2. Feature Unification: Workspace-এ কোনো একটি ক্রেট যদি `serde/derive` অন করে, তবে সব ক্রেটের
//    জন্য ফিচারটি অন হয়ে যায় (features must be additive)।
// 3. `cargo audit` / `cargo deny`: Production CI-তে vulnerability ও license চেক করতে ব্যবহৃত হয়।
