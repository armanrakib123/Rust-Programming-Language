//! # 003: Diverging Functions (`fn foo() -> !`)
//!
//! ## Core Concepts:
//! - যে ফাংশন কখনোই caller-এর কাছে ফিরে আসে না (অসীম event loop, OS kernel panic handler,
//!   process exit, বা error abort), তার return type `-> !` লেখা হয়।
//! - Compiler এটি ব্যবহার করে dead-code analysis ও match exhaustiveness নিশ্চিত করে।

pub fn fatal_abort(msg: &str) -> ! {
    eprintln!("FATAL: {}", msg);
    std::process::exit(1);
}

pub fn load_required_setting(val: Option<&str>) -> &str {
    match val {
        Some(v) => v,
        None => {
            // `fatal_abort` রিটার্ন টাইপ `!` হওয়ায় এখানে `&str` লাগে না
            fatal_abort("Missing critical setting")
        }
    }
}

fn main() {
    let env = load_required_setting(Some("production"));
    println!("Environment: {}", env);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_diverging_match_branch() {
        assert_eq!(load_required_setting(Some("staging")), "staging");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Embedded Rust (`#![no_std]`) এবং OS kernel (`main() -> !`)-এ entry point diverging হয়!
