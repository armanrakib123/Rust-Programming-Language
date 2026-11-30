//! # Equality Assertions and Custom Debug Formatter
//! 
//! এই মডিউলে কাস্টম স্ট্রাক্টের জন্য সমতা যাচাই (`PartialEq`) এবং ডিবাগ আউটপুট (`Debug`) কীভাবে টেস্ট করতে হয় তা দেখানো হয়েছে।
//!
//! ## Core Concepts:
//! 1. **`PartialEq`**: দুটি ইন্সট্যান্সের মধ্যে `==` তুলনা করার জন্য।
//! 2. **`Debug`**: `assert_eq!` ফেইল করলে ডিটেইলড ডিফারেন্স প্রিন্ট করার জন্য `{:?}` ফরম্যাটিং অপরিহার্য।
//! 3. কাস্টম টাইপের ক্ষেত্রে টেস্ট রাইটিং কৌশল।

#[derive(Debug, PartialEq)]
pub struct User {
    pub id: u64,
    pub username: String,
    pub active: bool,
}

impl User {
    pub fn new(id: u64, username: &str) -> Self {
        Self {
            id,
            username: username.to_string(),
            active: true,
        }
    }
}

fn main() {
    println!("=== Equality Assertions Demo ===");
    let u1 = User::new(1, "alice");
    let u2 = User::new(1, "alice");
    println!("Users are equal? {}", u1 == u2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_equality() {
        let user1 = User::new(42, "bob");
        let user2 = User::new(42, "bob");
        
        // PartialEq ইমপ্লিমেন্ট থাকার কারণে সরাসরি assert_eq! কাজ করবে
        assert_eq!(user1, user2, "User structs should be identical");
    }

    #[test]
    fn test_user_inequality() {
        let user1 = User::new(1, "charlie");
        let user2 = User::new(2, "charlie");

        // ভিন্ন আইডি হওয়ায় তারা সমান নয়
        assert_ne!(user1, user2);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. **Missing `Debug`**: কাস্টম টাইপে `#[derive(PartialEq, Debug)]` দিতে ভুলে গেলে `assert_eq!` কম্পাইল হবে না।
// 2. **Deep Comparison**: বড় কালেকশন বা নেস্টেড স্ট্রাক্টের ক্ষেত্রে গভীর তুলনা মেমোরি ও পারফরম্যান্সের ওপর প্রভাব ফেলতে পারে, তাই প্রয়োজন অনুযায়ী কাস্টম কম্পারিজন ফাংশন ব্যবহার করুন।
