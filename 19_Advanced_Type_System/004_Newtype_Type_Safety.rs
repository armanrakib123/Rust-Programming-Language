//! # 004: Newtype Type Safety (নিউটাইপ প্যাটার্ন — Compile-Time Domain Safety)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - "Primitive Obsession" (সব ID `u64` বা সব টাকা `f64` রাখা)-এর কারণে NASA Mars Climate Orbiter
//!   ধ্বংস হয়েছিল এবং ফাইন্যান্সিয়াল সিস্টেমে মিলিয়ন ডলারের বাগ হয়!
//! - Newtype (`struct UserId(u64);`, `struct OrderId(u64);`) শূন্য মেমোরি খরচে ভুল ID মেশানো compile-time-এ আটকায়!

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UserId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OrderId(pub u64);

/// Validated Email Newtype — private inner field থাকায় validation ছাড়া তৈরি করা অসম্ভব!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidEmail(String);

impl ValidEmail {
    pub fn parse(raw: &str) -> Result<Self, &'static str> {
        let trimmed = raw.trim();
        if trimmed.contains('@') && trimmed.contains('.') {
            Ok(Self(trimmed.to_string()))
        } else {
            Err("Invalid email format")
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

pub fn link_order_to_user(user: UserId, order: OrderId) -> String {
    format!("Linked Order({}) to User({})", order.0, user.0)
}

fn main() {
    let uid = UserId(101);
    let oid = OrderId(9001);
    println!("{}", link_order_to_user(uid, oid));
    // link_order_to_user(oid, uid); // <-- Compile Error! দুটোই u64 হলেও মেশানো যাবে না!

    let email = ValidEmail::parse("  engineer@google.com ").unwrap();
    println!("Validated email: {}", email.as_str());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_newtype_validation() {
        assert!(ValidEmail::parse("invalid").is_err());
        assert_eq!(ValidEmail::parse("a@b.com").unwrap().as_str(), "a@b.com");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. "Parse, don't validate": ইনপুট একবারে `ValidEmail::parse`-এ যাচাই করে নিলে ভেতরের
//    কোনো ফাংশনকে আর বারবার email valid কিনা চেক করতে হয় না!
