//! # 015: External Crates (`crates.io`, `serde`, `rand`, Dependency Resolution & Auditing)
//!
//! এই ফাইলে External Crates ব্যবহার, Dependency Sources (`crates.io`, `git`, `path`),
//! এবং Production Security Auditing (`cargo audit`, `cargo deny`) আলোচনা করা হয়েছে।
//!
//! ## Typical `Cargo.toml` for External Crates:
//! ```toml
//! [dependencies]
//! # ১. crates.io থেকে SemVer compatible ("^1.0.197")
//! serde = { version = "1.0", features = ["derive"] }
//! serde_json = "1.0"
//!
//! # ২. Local path dependency (Development / Monorepo)
//! my_local_lib = { path = "../my_local_lib" }
//!
//! # ৩. Git repository (Specific tag/rev pin করা উচিত Production-এ)
//! custom_sdk = { git = "https://github.com/org/sdk.git", tag = "v0.4.2" }
//!
//! [dev-dependencies]
//! # শুধু `cargo test` বা `cargo bench`-এ যুক্ত হবে, production binary-তে যাবে না!
//! criterion = "0.5"
//! proptest = "1.4"
//! ```
//!
//! ## External Crate ব্যবহারের উদাহরণ (Cargo project-এ `serde` থাকলে):
//! ```rust,ignore
//! use serde::{Deserialize, Serialize};
//!
//! #[derive(Serialize, Deserialize, Debug)]
//! struct UserEvent {
//!     user_id: u64,
//!     action: String,
//! }
//! ```
//!
//! নিচে `rustc`-compilable standard-library Rust কোডে **Zero-dependency JSON-like Serializer** ও
//! **SemVer Compatibility Checker** দেখানো হয়েছে যাতে external crate architecture-টি হাতে-কলমে বোঝা যায়:

pub mod semver_check {
    #[derive(Debug, PartialEq, Eq)]
    pub struct Version {
        pub major: u64,
        pub minor: u64,
        pub patch: u64,
    }

    impl Version {
        pub fn parse(s: &str) -> Result<Self, &'static str> {
            let parts: Vec<&str> = s.split('.').collect();
            if parts.len() != 3 {
                return Err("Expected MAJOR.MINOR.PATCH");
            }
            Ok(Self {
                major: parts[0].parse().map_err(|_| "Invalid major")?,
                minor: parts[1].parse().map_err(|_| "Invalid minor")?,
                patch: parts[2].parse().map_err(|_| "Invalid patch")?,
            })
        }

        /// Cargo-র Caret (`^`) compatibility rule যাচাই করে
        pub fn is_caret_compatible(&self, candidate: &Version) -> bool {
            if self.major > 0 {
                // ^1.2.3 -> >=1.2.3, <2.0.0
                candidate.major == self.major
                    && (candidate.minor, candidate.patch) >= (self.minor, self.patch)
            } else if self.minor > 0 {
                // ^0.2.3 -> >=0.2.3, <0.3.0 (0.x-এ minor বদলানো breaking!)
                candidate.major == 0
                    && candidate.minor == self.minor
                    && candidate.patch >= self.patch
            } else {
                // ^0.0.3 -> ==0.0.3 (0.0.x-এ patch-ও breaking!)
                candidate == self
            }
        }
    }
}

fn main() {
    use semver_check::Version;

    let req = Version::parse("1.2.0").unwrap();
    let cand1 = Version::parse("1.9.4").unwrap();
    let cand2 = Version::parse("2.0.0").unwrap();

    println!("^1.2.0 compatible with 1.9.4? {}", req.is_caret_compatible(&cand1));
    println!("^1.2.0 compatible with 2.0.0? {}", req.is_caret_compatible(&cand2));

    // Production Supply-Chain Security Tools:
    println!("\nProduction Supply-Chain Security Commands:");
    println!("  cargo audit   -> RustSec Advisory DB-তে পরিচিত CVE vulnerability খোঁজে");
    println!("  cargo deny    -> License, banned crates ও duplicate versions আটকায়");
    println!("  cargo tree    -> পুরো dependency graph ও duplicate crates দেখায়");
}

#[cfg(test)]
mod tests {
    use super::semver_check::Version;

    #[test]
    fn test_cargo_caret_rules() {
        let v1 = Version::parse("1.2.3").unwrap();
        assert!(v1.is_caret_compatible(&Version::parse("1.5.0").unwrap()));
        assert!(!v1.is_caret_compatible(&Version::parse("2.0.0").unwrap()));

        // 0.x.y-তে minor bump হলো breaking change!
        let v0 = Version::parse("0.2.3").unwrap();
        assert!(v0.is_caret_compatible(&Version::parse("0.2.9").unwrap()));
        assert!(!v0.is_caret_compatible(&Version::parse("0.3.0").unwrap()));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Cargo-তে `version = "1.2.3"` লেখা মানে আসলে `^1.2.3` (Caret requirement)।
//    মনে রাখবেন: `0.x.y` ভার্সনে Cargo minor version পরিবর্তনকে breaking মনে করে (`0.2` != `0.3`)!
// 2. `[dev-dependencies]` কেবল tests/examples-এ compile হয়—Production release binary-তে যায় না।
// 3. Production-এ `cargo tree -d` চালিয়ে দেখুন একই crate-এর একাধিক major version build হচ্ছে কিনা
//    (যেমন `rand 0.7` ও `rand 0.8` একসাথে থাকলে compile time ও binary size বাড়ে)।
