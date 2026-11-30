//! # 013: Cargo Workspaces (Monorepo Architecture at Scale)
//!
//! এই ফাইলে **Cargo Workspaces** কীভাবে একটি Monorepo-তে একাধিক interdependent package পরিচালনা করে,
//! shared `Cargo.lock` ও shared `target/` directory-র সুবিধা আলোচনা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - Google, Cloudflare, Discord, এবং AWS-এর মতো কোম্পানিগুলো শত শত microservice ও shared library
//!   একটি **Workspace**-এ রাখে।
//! - পুরো workspace-এর জন্য মাত্র **১টি `Cargo.lock`** এবং **১টি `target/`** থাকে—ফলে dependency
//!   version conflict হয় না এবং duplicate compilation কমে!
//!
//! ## Virtual Workspace `Cargo.toml` (Root-এ থাকবে):
//! ```toml
//! [workspace]
//! resolver = "2"
//! members = [
//!     "crates/core_models",
//!     "crates/billing_lib",
//!     "services/api_server",
//! ]
//! ```
//!
//! ## Directory Tree:
//! ```text
//! my_monorepo/
//! ├── Cargo.toml              <-- Virtual Manifest (`[package]` নেই, শুধু `[workspace]`)
//! ├── Cargo.lock              <-- পুরো monorepo-র জন্য একটাই lockfile
//! ├── target/                 <-- সব member-এর shared build cache
//! ├── crates/
//! │   ├── core_models/Cargo.toml
//! │   └── billing_lib/Cargo.toml  (`core_models = { path = "../core_models" }`)
//! └── services/
//!     └── api_server/Cargo.toml   (`billing_lib = { path = "../../crates/billing_lib" }`)
//! ```
//!
//! ## Workspace CLI Commands:
//! - `cargo test --workspace`          -> সব member crate-এর test একসাথে চালায়
//! - `cargo build -p api_server`       -> শুধু `api_server` ও তার dependencies build করে
//! - `cargo clippy --workspace --all-targets` -> পুরো monorepo lint করে

/// একটি Workspace-এ একাধিক crate-এর dependency graph কীভাবে কাজ করে তার মডেল
pub mod workspace_sim {
    use std::collections::HashMap;

    #[derive(Debug)]
    pub struct WorkspaceMember {
        pub name: &'static str,
        pub deps: Vec<&'static str>,
    }

    /// Topological check: Workspace-এ কোনো circular crate dependency আছে কিনা যাচাই করে
    pub fn has_cycle(members: &[WorkspaceMember]) -> bool {
        let graph: HashMap<&str, &[&str]> = members
            .iter()
            .map(|m| (m.name, m.deps.as_slice()))
            .collect();

        // 0 = unvisited, 1 = visiting, 2 = visited
        let mut state: HashMap<&str, u8> = HashMap::new();

        fn dfs<'a>(
            node: &'a str,
            graph: &HashMap<&'a str, &[&'a str]>,
            state: &mut HashMap<&'a str, u8>,
        ) -> bool {
            match state.get(node) {
                Some(1) => return true,  // Cycle পাওয়া গেছে!
                Some(2) => return false, // আগেই যাচাই হয়েছে
                _ => {}
            }
            state.insert(node, 1);
            if let Some(&neighbors) = graph.get(node) {
                for &next in neighbors {
                    if dfs(next, graph, state) {
                        return true;
                    }
                }
            }
            state.insert(node, 2);
            false
        }

        members.iter().any(|m| dfs(m.name, &graph, &mut state))
    }
}

fn main() {
    use workspace_sim::{has_cycle, WorkspaceMember};

    let monorepo = vec![
        WorkspaceMember { name: "core_models", deps: vec![] },
        WorkspaceMember { name: "billing_lib", deps: vec!["core_models"] },
        WorkspaceMember { name: "api_server", deps: vec!["core_models", "billing_lib"] },
    ];

    println!("Workspace members: {:?}", monorepo);
    println!("Circular dependency exists? {}", has_cycle(&monorepo));
}

#[cfg(test)]
mod tests {
    use super::workspace_sim::*;

    #[test]
    fn test_valid_dag_workspace_has_no_cycle() {
        let members = vec![
            WorkspaceMember { name: "core", deps: vec![] },
            WorkspaceMember { name: "api", deps: vec!["core"] },
        ];
        assert!(!has_cycle(&members));
    }

    #[test]
    fn test_cyclic_workspace_detected() {
        let members = vec![
            WorkspaceMember { name: "a", deps: vec!["b"] },
            WorkspaceMember { name: "b", deps: vec!["a"] },
        ];
        assert!(has_cycle(&members));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Cargo Crate Graph অবশ্যই একটি **DAG** (Directed Acyclic Graph) হতে হবে—দুটি crate একে
//    অপরের ওপর নির্ভর (circular dependency) করতে পারে না!
// 2. `resolver = "2"` Virtual Workspace root `Cargo.toml`-এ অবশ্যই দেবেন! নাহলে Rust 2021 edition-এও
//    feature unification-এর পুরনো bug (dev-dependency-র feature normal dependency-তে leak হওয়া) ঘটতে পারে।
// 3. Workspace split করলে incremental compile time নাটকীয়ভাবে কমে।
