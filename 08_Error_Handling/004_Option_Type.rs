//! # `Option<T>` Type - Null Pointer Exception-এর চিরস্থায়ী সমাধান
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! Tony Hoare `null` রেফারেন্সকে বলেছিলেন "Billion Dollar Mistake"। C/C++/Java-তে যেকোনো
//! পয়েন্টার বা রেফারেন্স `null` হতে পারে এবং রানটাইমে ক্র্যাশ করে। Rust-এ `null` নেই!
//! এর বদলে কোনো মান থাকতেও পারে বা নাও থাকতে পারে তা বোঝাতে `Option<T>` ব্যবহৃত হয়।
//!
//! ## Core Concepts:
//! 1. **Null-Pointer Optimization (NPO)**: `Option<&T>`, `Option<Box<T>>`, বা `Option<NonZeroU64>`-এর
//!    মেমরি সাইজ ঠিক `T`-এর সমান হয় (0 extra bytes)! কারণ কম্পাইলার `0x0` অ্যাড্রেসকে `None` হিসেবে ব্যবহার করে।
//! 2. **`Option` -> `Result` রূপান্তর**: `ok_or` বা `ok_or_else` ব্যবহার করে অনুপস্থিত মানকে
//!    অর্থবহ ত্রুটিতে রূপান্তর করা যায়।

use std::collections::HashMap;
use std::mem::size_of;

#[derive(Debug, Clone, PartialEq)]
struct UserProfile {
    id: u64,
    username: String,
    email: Option<String>, // ইমেইল ঐচ্ছিক হতে পারে
}

/// ডেটাবেস থেকে ইউজার খোঁজার সিমুলেশন। ইউজার না থাকলে ত্রুটি নয়, বরং `None` ফেরত দেওয়া স্বাভাবিক।
fn find_user<'a>(db: &'a HashMap<u64, UserProfile>, user_id: u64) -> Option<&'a UserProfile> {
    db.get(&user_id)
}

/// `Option` এবং এর কম্বিনেটর (`and_then`, `map`, `filter`) ব্যবহার করে ইউজারের ইমেইল ডোমেইন বের করা।
fn get_user_email_domain(db: &HashMap<u64, UserProfile>, user_id: u64) -> Option<String> {
    find_user(db, user_id)
        .and_then(|user| user.email.as_ref()) // Option<&String>
        .and_then(|email| email.split('@').nth(1)) // Option<&str>
        .filter(|domain| !domain.is_empty()) // খালি ডোমেইন বাদ
        .map(|domain| domain.to_lowercase())
}

/// `Option`-কে `Result`-এ রূপান্তর (`ok_or_else`) যখন মানটি বাধ্যতামূলক।
fn require_user_email(db: &HashMap<u64, UserProfile>, user_id: u64) -> Result<String, String> {
    let user = find_user(db, user_id)
        .ok_or_else(|| format!("ইউজার আইডি {} পাওয়া যায়নি", user_id))?;

    user.email
        .clone()
        .ok_or_else(|| format!("ইউজার '{}' এর কোনো ইমেইল সেট করা নেই", user.username))
}

fn main() {
    println!("=== Option<T> ও Null-Pointer Optimization ডেমো ===");

    // Null-Pointer Optimization (NPO) যাচাই
    println!("size_of::<&u64>() = {} bytes", size_of::<&u64>());
    println!("size_of::<Option<&u64>>() = {} bytes", size_of::<Option<&u64>>());
    println!("size_of::<Option<Box<i32>>>() = {} bytes", size_of::<Option<Box<i32>>>());

    let mut db = HashMap::new();
    db.insert(
        1,
        UserProfile {
            id: 1,
            username: "rahman".into(),
            email: Some("Rahman@Google.com".into()),
        },
    );
    db.insert(
        2,
        UserProfile {
            id: 2,
            username: "anika".into(),
            email: None,
        },
    );

    println!("ইউজার ১-এর ডোমেইন: {:?}", get_user_email_domain(&db, 1));
    println!("ইউজার ২-এর ডোমেইন: {:?}", get_user_email_domain(&db, 2));
    println!("ইউজার ৯৯-এর ডোমেইন: {:?}", get_user_email_domain(&db, 99));

    // Option থেকে Result রূপান্তর
    for id in [1, 2, 99] {
        match require_user_email(&db, id) {
            Ok(email) => println!("ইউজার {}: বাধ্যতামূলক ইমেইল = {}", id, email),
            Err(err) => println!("ইউজার {}: ত্রুটি = {}", id, err),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_db() -> HashMap<u64, UserProfile> {
        let mut db = HashMap::new();
        db.insert(
            10,
            UserProfile {
                id: 10,
                username: "tanim".into(),
                email: Some("tanim@Example.ORG".into()),
            },
        );
        db.insert(
            20,
            UserProfile {
                id: 20,
                username: "no_mail".into(),
                email: None,
            },
        );
        db
    }

    #[test]
    fn test_email_domain_extraction() {
        let db = sample_db();
        assert_eq!(get_user_email_domain(&db, 10), Some("example.org".into()));
        assert_eq!(get_user_email_domain(&db, 20), None);
        assert_eq!(get_user_email_domain(&db, 30), None);
    }

    #[test]
    fn test_option_to_result() {
        let db = sample_db();
        assert_eq!(require_user_email(&db, 10), Ok("tanim@Example.ORG".into()));
        assert!(require_user_email(&db, 20).is_err());
        assert!(require_user_email(&db, 999).is_err());
    }

    #[test]
    fn test_npo_size_guarantee() {
        assert_eq!(size_of::<&str>(), size_of::<Option<&str>>());
        assert_eq!(size_of::<Box<u64>>(), size_of::<Option<Box<u64>>>());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. `Option<T>` থেকে ভেতরের রেফারেন্স পেতে `.as_ref()` ব্যবহার করুন, নতুবা `map`/`and_then`
//    ভ্যালুটিকে Move করে নেবে (Ownership error)।
// ২. `Option::take()` খুবই শক্তিশালী মেথড: এটি `&mut Option<T>` থেকে মানটি বের করে নিয়ে
//    জায়গাটিতে `None` বসিয়ে দেয়—লিঙ্কড লিস্ট বা স্টেট মেশিনে Ownership সরাতে এটি অপরিহার্য।
// ৩. ইন্টারভিউতে NPO (Null-Pointer Optimization) সম্পর্কে জিজ্ঞেস করলে `NonNull` ও `NonZero*`
//    টাইপগুলোর উদাহরণ দিন।
