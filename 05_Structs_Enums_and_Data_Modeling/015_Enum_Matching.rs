//! # 015: Advanced Enum Pattern Matching (প্যাটার্ন ম্যাচিং ও গার্ডস)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! Rust-এর `match`, `if let`, `while let`, `let ... else`, এবং `matches!` ম্যাক্রো কেবল switch-case
//! নয়—এগুলো শক্তিশালী **Structural Destructuring** ইঞ্জিন! জটিল ডেটা স্ট্রাকচার থেকে গভীরের
//! মান বের করা, রেঞ্জ ও মাল্টি-প্যাটার্ন ম্যাচ করা, এবং `@` binding জানা অত্যন্ত জরুরি।
//!
//! ## Core Concepts:
//! - **Match Guards (`if condition`)**: প্যাটার্ন ম্যাচের সাথে অতিরিক্ত runtime শর্ত।
//! - **`@` Bindings (`id @ 100..=199`)**: রেঞ্জ বা sub-pattern ম্যাচ করার সাথে সাথে পুরো মানটি ভেরিয়েবলে রাখা।
//! - **`let ... else` (Rust 1.65+)**: Early return-এর জন্য সবচেয়ে পরিষ্কার সিনট্যাক্স (indentation কমায়)।
//! - **`if let` ও `while let`**: কেবল একটি variant-এ আগ্রহী হলে বয়লারপ্লেট কমায়।

#[derive(Debug)]
enum Command {
    Authenticate { user: String, level: u8 },
    BatchWrite(Vec<i32>),
    HealthCheck(u16),
    Shutdown,
}

fn process_command(cmd: &Command) -> String {
    match cmd {
        // Match guard: কেবল `level >= 5` হলেই Admin হিসেবে গ্রহণ
        Command::Authenticate { user, level } if *level >= 5 => {
            format!("Admin '{}' authenticated (level {})", user, level)
        }
        Command::Authenticate { user, .. } => {
            format!("Standard user '{}' authenticated", user)
        }
        // Slice pattern matching inside tuple variant!
        Command::BatchWrite(items) => match items.as_slice() {
            [] => String::from("Empty batch skipped"),
            [only] => format!("Single item write: {}", only),
            [first, .., last] => format!("Batch of {}: first={}, last={}", items.len(), first, last),
        },
        // `@` binding with range pattern
        Command::HealthCheck(code @ 200..=299) => {
            format!("Healthy response code: {}", code)
        }
        Command::HealthCheck(code @ (500 | 502 | 503)) => {
            format!("Critical server failure code: {}", code)
        }
        Command::HealthCheck(other) => {
            format!("Other status code: {}", other)
        }
        Command::Shutdown => String::from("System shutting down"),
    }
}

/// `let ... else` (Rust 1.65+): happy path-কে মূল ফ্লো-তে রেখে error/none case-এ early return।
fn extract_admin_name(cmd: &Command) -> Option<&str> {
    let Command::Authenticate { user, level } = cmd else {
        return None;
    };
    if *level >= 5 {
        Some(user.as_str())
    } else {
        None
    }
}

fn main() {
    println!("=== 015: Enum Pattern Matching ===");
    let cmds = [
        Command::Authenticate { user: "root".into(), level: 10 },
        Command::BatchWrite(vec![10, 20, 30, 40]),
        Command::HealthCheck(204),
        Command::HealthCheck(503),
        Command::Shutdown,
    ];

    for c in &cmds {
        println!("{}", process_command(c));
    }

    println!("Extracted admin: {:?}", extract_admin_name(&cmds[0]));

    // `while let` দিয়ে stack থেকে pop করা
    let mut stack = vec![1, 2, 3];
    print!("Popping with while let: ");
    while let Some(top) = stack.pop() {
        print!("{} ", top);
    }
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pattern_matching_guards_and_at_binding() {
        let admin = Command::Authenticate { user: "alice".into(), level: 8 };
        assert_eq!(process_command(&admin), "Admin 'alice' authenticated (level 8)");
        assert_eq!(extract_admin_name(&admin), Some("alice"));

        let hc = Command::HealthCheck(200);
        assert_eq!(process_command(&hc), "Healthy response code: 200");
    }

    #[test]
    fn test_slice_patterns() {
        assert_eq!(process_command(&Command::BatchWrite(vec![])), "Empty batch skipped");
        assert_eq!(process_command(&Command::BatchWrite(vec![9])), "Single item write: 9");
        assert_eq!(
            process_command(&Command::BatchWrite(vec![1, 2, 3])),
            "Batch of 3: first=1, last=3"
        );
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Common Pitfall: Match guard (`if *level >= 5`) থাকলে compiler-এর exhaustiveness checker
//    guard condition-কে সত্য ধরে নিতে পারে না; তাই নিচে অবশ্যই একটি fallback arm রাখতে হয়।
// 2. `let ... else` ব্যবহার করলে কোডের pyramid-of-doom (nested `if let`) দূর হয় এবং
//    variable-গুলো outer scope-এ সরাসরি available হয়!
