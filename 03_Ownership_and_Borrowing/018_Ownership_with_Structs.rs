//! # Topic: Ownership with Structs (স্ট্রাক্ট-এর সাথে ওনারশিপ ও লাইফটাইম)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - সাধারণত Structs তাদের ফিল্ডের ডেটার **Owner** হয় (`String`, `Vec<T>`), যাতে struct-টি
//!   স্বাধীনভাবে যেকোনো জায়গায় move করা যায় এবং lifetime ঝামেলা না থাকে।
//! - তবে Zero-Copy Parser বা View Struct-এ পারফরম্যান্সের জন্য Struct reference (`&'a str`)
//!   ধারণ করতে পারে — সেক্ষেত্রে explicit Lifetime parameter `<'a>` বাধ্যতামূলক।
//!
//! ## Core Concepts:
//! - Owned Fields vs Borrowed Fields (`struct View<'a>`)
//! - Method receivers: `&self` (read), `&mut self` (mutate), `self` (consume/transform)
//! - Field-level partial move & borrow splitting in methods

/// Owned Struct: নিজের ডেটার পূর্ণ মালিক, কোনো lifetime annotation লাগে না।
#[derive(Debug, Clone)]
pub struct UserAccount {
    pub username: String,
    pub email: String,
    pub login_count: u32,
}

impl UserAccount {
    pub fn new(username: &str, email: &str) -> Self {
        Self {
            username: username.to_string(),
            email: email.to_string(),
            login_count: 0,
        }
    }

    // `&self` — Immutable borrow (কেবল পড়ে)
    pub fn summary(&self) -> String {
        format!("{} <{}> (logins: {})", self.username, self.email, self.login_count)
    }

    // `&mut self` — Mutable borrow (ইন-প্লেস আপডেট করে)
    pub fn record_login(&mut self) {
        self.login_count += 1;
    }

    // `self` — Ownership consume করে অন্য টাইপে রূপান্তর করে
    pub fn into_username(self) -> String {
        self.username // শুধু `username` move হয়ে বের হচ্ছে; `email` এখানে drop হয়ে যাবে!
    }
}

/// Borrowed View Struct: কোনো Heap allocation ছাড়াই মূল স্ট্রিং থেকে slice ধারণ করে!
#[derive(Debug, PartialEq)]
pub struct LogView<'a> {
    pub level: &'a str,
    pub message: &'a str,
}

impl<'a> LogView<'a> {
    pub fn parse(line: &'a str) -> Option<Self> {
        let (level, message) = line.split_once(':')?;
        Some(Self {
            level: level.trim(),
            message: message.trim(),
        })
    }
}

fn main() {
    let mut user = UserAccount::new("tariq_dev", "tariq@example.com");
    user.record_login();
    println!("User summary: {}", user.summary());

    let uname = user.into_username();
    println!("Extracted username (UserAccount consumed): {}", uname);

    // Zero-copy LogView demo
    let raw_log = String::from("ERROR: Connection refused by upstream");
    if let Some(view) = LogView::parse(&raw_log) {
        println!("Zero-copy parsed => level={}, msg={}", view.level, view.message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_account_methods() {
        let mut u = UserAccount::new("alice", "a@b.com");
        assert_eq!(u.login_count, 0);
        u.record_login();
        assert_eq!(u.login_count, 1);
        assert_eq!(u.into_username(), "alice");
    }

    #[test]
    fn test_log_view_zero_copy() {
        let line = "WARN: High CPU";
        let view = LogView::parse(line).unwrap();
        assert_eq!(view.level, "WARN");
        assert_eq!(view.message, "High CPU");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Owned Struct First: নতুন প্রজেক্ট বা struct ডিজাইনের সময় শুরুতে owned fields (`String`,
//    `Vec`) রাখুন। কেবল profiling-এ allocation bottleneck প্রমাণিত হলেই `<'a>` borrowed
//    view struct ব্যবহার করুন — কারণ `<'a>` ভাইরাস-এর মতো পুরো codebase-এ ছড়িয়ে পড়ে।
// 2. Method Borrowing Entire `self`: একটি `&mut self` মেথড পুরো struct-কে borrow করে;
//    অথচ আলাদা ফিল্ডে সরাসরি অ্যাক্সেস (`&mut self.a`, `&self.b`) করলে borrow checker
//    disjoint borrowing অনুমোদন করে! তাই বড় struct-এর helper function আলাদা ফিল্ড নিতে পারে।
