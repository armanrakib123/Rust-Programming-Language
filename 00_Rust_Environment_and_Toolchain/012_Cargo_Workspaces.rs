//! # 012: Cargo Workspaces (কার্গো ওয়ার্কস্পেস ও মনোরিপো আর্কিটেকচার)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! বড় সিস্টেমকে আলাদা ক্রেটে ভাগ করা (যেমন `domain`, `api-server`, `worker`, `cli`) এবং সব ক্রেটের
//! জন্য একক `Cargo.lock` ও শেয়ার্ড `target/` ডিরেক্টরি ব্যবহার করতে Cargo Workspaces ব্যবহৃত হয়।
//! এতে compile time ও ডিস্ক স্পেস নাটকীয়ভাবে কমে।
//!
//! ## Root `Cargo.toml` Example & CLI Commands
//! ```toml
//! [workspace]
//! resolver = "2"
//! members = ["crates/core", "crates/api", "crates/worker"]
//!
//! [workspace.package]
//! edition = "2021"
//! license = "Apache-2.0"
//!
//! [workspace.dependencies]
//! serde = { version = "1.0", features = ["derive"] }
//! ```
//! ```bash
//! cargo build --workspace           # পুরো ওয়ার্কস্পেস বিল্ড
//! cargo test -p core                # শুধু `core` প্যাকেজের টেস্ট চালানো
//! cargo run -p api                  # `api` বাইনারি চালানো
//! ```

use std::collections::{HashMap, HashSet};

/// ওয়ার্কস্পেসের অভ্যন্তরীণ ক্রেট ডিপেন্ডেন্সি গ্রাফ মডেল করে।
#[derive(Debug, Default)]
struct WorkspaceGraph {
    members: HashMap<String, Vec<String>>,
}

impl WorkspaceGraph {
    fn add_member(&mut self, name: &str, internal_deps: Vec<&str>) {
        self.members.insert(
            name.to_string(),
            internal_deps.into_iter().map(String::from).collect(),
        );
    }

    /// নির্দিষ্ট ক্রেট পরিবর্তন হলে কোন কোন ডাউনস্ট্রিম ক্রেট পুনরায় টেস্ট করতে হবে (Affected Analysis)।
    fn affected_crates(&self, changed: &str) -> Vec<String> {
        let mut affected = HashSet::new();
        affected.insert(changed.to_string());

        loop {
            let mut added = false;
            for (pkg, deps) in &self.members {
                if !affected.contains(pkg) && deps.iter().any(|d| affected.contains(d)) {
                    affected.insert(pkg.clone());
                    added = true;
                }
            }
            if !added {
                break;
            }
        }
        let mut result: Vec<String> = affected.into_iter().collect();
        result.sort();
        result
    }
}

fn main() {
    let mut ws = WorkspaceGraph::default();
    ws.add_member("domain", vec![]);
    ws.add_member("storage", vec!["domain"]);
    ws.add_member("api", vec!["domain", "storage"]);
    ws.add_member("cli", vec!["domain"]);

    println!("If `domain` changes, rebuild/test: {:?}", ws.affected_crates("domain"));
    println!("If `cli` changes, rebuild/test: {:?}", ws.affected_crates("cli"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_affected_crates_propagation() {
        let mut ws = WorkspaceGraph::default();
        ws.add_member("core", vec![]);
        ws.add_member("service", vec!["core"]);
        ws.add_member("gateway", vec!["service"]);
        ws.add_member("unrelated", vec![]);

        let affected = ws.affected_crates("core");
        assert_eq!(affected, vec!["core", "gateway", "service"]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `resolver = "2"`: Workspace-এ অবশ্যই `resolver = "2"` সেট করুন; নইলে `dev-dependencies`
//    বা platform-specific features অকারণে production build-এ যুক্ত হয়ে যেতে পারে।
// 2. Compile Time Optimization: বড় প্রোজেক্টকে একাধিক crate-এ ভাগ করলে Cargo সেগুলোকে
//    সমান্তরালভাবে কম্পাইল করতে পারে এবং ছোট পরিবর্তনে পুরো কোড রি-কম্পাইল করতে হয় না।
// 3. `[workspace.dependencies]`: ডিপেন্ডেন্সি ভার্সন এক জায়গায় কেন্দ্রীভূত রাখলে version drift হয় না।
