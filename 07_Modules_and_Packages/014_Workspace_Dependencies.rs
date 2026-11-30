//! # 014: Workspace Dependencies (`[workspace.dependencies]` Inheritance)
//!
//! এই ফাইলে Rust 1.64+-এর অন্যতম সেরা Monorepo ফিচার **Workspace Dependency Inheritance** আলোচনা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - ধরুন আপনার monorepo-তে ৩০টি microservice আছে এবং সবাই `serde`, `tokio`, `tracing` ব্যবহার করে।
//! - আগে প্রতিটি crate-এ আলাদা করে version (`tokio = "1.38"`) লিখতে হতো—যা version drift ও duplicate
//!   compilation তৈরি করত।
//! - এখন Root `Cargo.toml`-এ version একবার define করে সব member-এ `.workspace = true` লেখা যায়!
//!
//! ## Root `Cargo.toml` Example:
//! ```toml
//! [workspace]
//! resolver = "2"
//! members = ["crates/shared", "services/gateway"]
//!
//! [workspace.package]
//! edition = "2021"
//! license = "Apache-2.0"
//! repository = "https://github.com/org/monorepo"
//!
//! [workspace.dependencies]
//! serde = { version = "1.0", features = ["derive"] }
//! tokio = { version = "1.38", features = ["full"] }
//! anyhow = "1.0"
//! shared = { path = "crates/shared" } # Internal crate-ও এখানে রাখা যায়!
//! ```
//!
//! ## Member `services/gateway/Cargo.toml` Example:
//! ```toml
//! [package]
//! name = "gateway"
//! version = "0.1.0"
//! edition.workspace = true
//! license.workspace = true
//!
//! [dependencies]
//! serde.workspace = true
//! tokio = { workspace = true, features = ["macros"] } # অতিরিক্ত feature যোগ করা যায়!
//! shared.workspace = true
//! ```

/// Workspace-level version & feature inheritance মডেলে কীভাবে কাজ করে তার Simulation
pub mod dep_inheritance {
    use std::collections::{BTreeSet, HashMap};

    #[derive(Debug, Clone)]
    pub struct DepSpec {
        pub version: String,
        pub features: BTreeSet<String>,
    }

    pub struct WorkspaceResolver {
        root_deps: HashMap<String, DepSpec>,
    }

    impl WorkspaceResolver {
        pub fn new() -> Self {
            Self { root_deps: HashMap::new() }
        }

        pub fn register_root_dep(&mut self, name: &str, version: &str, features: &[&str]) {
            self.root_deps.insert(
                name.to_string(),
                DepSpec {
                    version: version.to_string(),
                    features: features.iter().map(|s| s.to_string()).collect(),
                },
            );
        }

        /// Member crate root-এর dependency inherit করে এবং চাইলে extra features যোগ করে
        pub fn inherit_for_member(
            &self,
            name: &str,
            extra_features: &[&str],
        ) -> Result<DepSpec, String> {
            let base = self
                .root_deps
                .get(name)
                .ok_or_else(|| format!("Dependency '{}' not found in [workspace.dependencies]", name))?;

            let mut resolved = base.clone();
            for &f in extra_features {
                resolved.features.insert(f.to_string());
            }
            Ok(resolved)
        }
    }
}

fn main() {
    use dep_inheritance::WorkspaceResolver;

    let mut ws = WorkspaceResolver::new();
    ws.register_root_dep("serde", "1.0.203", &["derive"]);
    ws.register_root_dep("tokio", "1.38.0", &["rt-multi-thread"]);

    let gateway_tokio = ws.inherit_for_member("tokio", &["macros", "signal"]).unwrap();
    println!("Resolved `tokio` for gateway: {:?}", gateway_tokio);
}

#[cfg(test)]
mod tests {
    use super::dep_inheritance::WorkspaceResolver;

    #[test]
    fn test_workspace_inheritance_merges_features() {
        let mut ws = WorkspaceResolver::new();
        ws.register_root_dep("serde", "1.0", &["derive"]);

        let spec = ws.inherit_for_member("serde", &["rc"]).unwrap();
        assert_eq!(spec.version, "1.0");
        assert!(spec.features.contains("derive"));
        assert!(spec.features.contains("rc"));
    }

    #[test]
    fn test_missing_root_dep_returns_error() {
        let ws = WorkspaceResolver::new();
        assert!(ws.inherit_for_member("unknown", &[]).is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `[workspace.dependencies]`-এ রাখা কোনো crate যদি কোন member-ই ব্যবহার না করে, তবে সেটি
//    compile হয় না—এটি শুধু একটি centralized version catalog!
// 2. Pitfall: Member `Cargo.toml`-এ `default-features = false` লিখতে চাইলে তা অবশ্যই root
//    `[workspace.dependencies]`-এ দিতে হবে; member থেকে `default-features = false` override করা যায় না,
//    শুধু নতুন features **যোগ** করা যায় (Cargo features are additive)!
// 3. `[workspace.lints.clippy]` (Rust 1.74+) দিয়ে পুরো monorepo-তে একই Clippy rules enforce করা যায়।
