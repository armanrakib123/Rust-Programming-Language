//! # 020: Rust Development Workflow (প্রোডাকশন ডেভেলপমেন্ট ও CI/CD ওয়ার্কফ্লো)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! এককভাবে কোড লেখা আর টিমের সাথে প্রোডাকশন-গ্রেড Rust সার্ভিস শিপ করার মধ্যে পার্থক্য হলো
//! একটি সুশৃঙ্খল local + CI pipeline:
//! `Edit -> cargo check -> cargo fmt -> cargo clippy -> cargo test -> cargo doc -> Release Build`।
//!
//! ## Complete Local & CI Pre-Merge Checklist (Bash)
//! ```bash
//! cargo fmt --all -- --check
//! cargo clippy --all-targets --all-features -- -D warnings
//! cargo test --workspace --all-features
//! cargo test --doc
//! RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
//! cargo build --release --locked
//! ```

/// একটি CI/CD ওয়ার্কফ্লো পাইপলাইনের প্রতিটি ধাপ ও ফলাফল মডেল করে।
#[derive(Debug, Clone, PartialEq, Eq)]
enum StageStatus {
    Passed,
    Failed(String),
}

#[derive(Debug)]
struct PipelineStage {
    name: &'static str,
    command: &'static str,
    status: StageStatus,
}

/// Fail-fast CI রানার: প্রথম ব্যর্থ ধাপে পাইপলাইন থামিয়ে দেয়।
fn run_ci_pipeline(stages: &[PipelineStage]) -> Result<usize, (&'static str, &str)> {
    let mut executed = 0;
    for stage in stages {
        executed += 1;
        if let StageStatus::Failed(ref reason) = stage.status {
            return Err((stage.name, reason.as_str()));
        }
    }
    Ok(executed)
}

fn build_standard_workflow(clippy_clean: bool) -> Vec<PipelineStage> {
    vec![
        PipelineStage {
            name: "Format Check",
            command: "cargo fmt --all -- --check",
            status: StageStatus::Passed,
        },
        PipelineStage {
            name: "Clippy Lint",
            command: "cargo clippy --all-targets -- -D warnings",
            status: if clippy_clean {
                StageStatus::Passed
            } else {
                StageStatus::Failed(String::from("Found clippy::unwrap_used in src/api.rs"))
            },
        },
        PipelineStage {
            name: "Unit & Integration Tests",
            command: "cargo test --workspace",
            status: StageStatus::Passed,
        },
        PipelineStage {
            name: "Locked Release Build",
            command: "cargo build --release --locked",
            status: StageStatus::Passed,
        },
    ]
}

fn main() {
    let pipeline = build_standard_workflow(true);
    for step in &pipeline {
        println!("Step: {:<25} | Cmd: {}", step.name, step.command);
    }

    match run_ci_pipeline(&pipeline) {
        Ok(count) => println!("CI Pipeline SUCCEEDED ({} stages passed)!", count),
        Err((stage, msg)) => eprintln!("CI Pipeline FAILED at [{}]: {}", stage, msg),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_green_pipeline_runs_all_stages() {
        let stages = build_standard_workflow(true);
        assert_eq!(run_ci_pipeline(&stages), Ok(4));
    }

    #[test]
    fn test_pipeline_fails_fast_on_lint_error() {
        let stages = build_standard_workflow(false);
        let err = run_ci_pipeline(&stages).unwrap_err();
        assert_eq!(err.0, "Clippy Lint");
        assert!(err.1.contains("unwrap_used"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `--locked` Flag in CI: প্রোডাকশন বিল্ডে `cargo build --release --locked` ব্যবহার করুন।
//    `Cargo.toml` ও `Cargo.lock` অমিল থাকলে এটি সাথে সাথে বিল্ড থামিয়ে দেবে (Supply-chain safety)।
// 2. Inner Loop vs Outer Loop: কোডিংয়ের সময় দ্রুত ফিডব্যাকের জন্য `cargo check` / `cargo watch -x test`
//    ব্যবহার করুন, এবং PR করার আগে পূর্ণাঙ্গ `fmt + clippy + test --locked` চালান।
// 3. Caching in CI: `Swatinem/rust-cache` বা `sccache` ব্যবহার করলে CI বিল্ড সময় ১৫ মিনিট থেকে
//    ২-৩ মিনিটে নেমে আসে।
