//! # 002: Named-Field Structs (নেমড-ফিল্ড স্ট্রাক্ট ও কনস্ট্রাক্টর প্যাটার্ন)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! বড় সিস্টেমে (যেমন Microservices Config, User Profile, API Payload) ডেটার প্রতিটি অংশের
//! সুস্পষ্ট নাম থাকা কোডের পঠনযোগ্যতা ও maintainability বাড়ায় এবং ভুল positional argument
//! পাস করার সম্ভাবনা দূর করে।
//!
//! ## Core Concepts:
//! - **Field Init Shorthand**: ভেরিয়েবলের নাম ও struct field-এর নাম এক হলে `email` লিখলেই হয় (`email: email` লাগে না)।
//! - **Destructuring**: `let User { username, .. } = user;` দিয়ে সহজেই field বের করা যায়।
//! - **Visibility (`pub`)**: অন্য module থেকে access করতে struct ও তার প্রয়োজনীয় field উভয়েই `pub` থাকতে হয়।

mod auth {
    #[derive(Debug, Clone, PartialEq)]
    pub struct Account {
        pub username: String,
        pub role: String,
        password_hash: String, // Private field: বাইরের module থেকে সরাসরি পড়া বা বদলানো যাবে না!
        pub is_verified: bool,
    }

    impl Account {
        /// Encapsulated constructor: `password_hash` validation ও private field সেট করে।
        pub fn new(username: String, role: String, raw_password: &str) -> Result<Self, &'static str> {
            if raw_password.len() < 8 {
                return Err("Password must be at least 8 characters");
            }
            // Field Init Shorthand (`username`, `role`)
            let password_hash = format!("hashed_{}", raw_password);
            Ok(Self {
                username,
                role,
                password_hash,
                is_verified: false,
            })
        }

        pub fn verify_password(&self, candidate: &str) -> bool {
            self.password_hash == format!("hashed_{}", candidate)
        }
    }
}

fn main() {
    println!("=== 002: Named-Field Structs ===");
    let acc = auth::Account::new(
        String::from("tanvir_dev"),
        String::from("StaffEngineer"),
        "super_secret_99",
    )
    .expect("Valid account");

    println!("Created account: {} ({})", acc.username, acc.role);
    println!("Password match? {}", acc.verify_password("super_secret_99"));

    // Pattern destructuring with `..` (বাকি private/unused field ignore করা)
    let auth::Account {
        username,
        is_verified,
        ..
    } = &acc;
    println!("Destructured -> user: {}, verified: {}", username, is_verified);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encapsulated_account() {
        let acc = auth::Account::new("alice".into(), "admin".into(), "password123").unwrap();
        assert!(acc.verify_password("password123"));
        assert!(!acc.verify_password("wrong"));
    }

    #[test]
    fn test_short_password_rejected() {
        let res = auth::Account::new("bob".into(), "user".into(), "123");
        assert!(res.is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Invariant Enforcement: Production-এ struct-এর যদি কোনো business rule থাকে (যেমন password length >= 8),
//    তবে অন্তত একটি field private রাখুন যাতে বাইরের কোড `Account { ... }` literal দিয়ে সরাসরি
//    invalid instance তৈরি করতে না পারে; কেবল `Account::new()` দিয়েই তৈরি করতে বাধ্য হয়!
// 2. Destructuring-এ `..` ব্যবহার করতে হলে যদি private field থাকে তবেই কেবল `..` দিয়ে তা skip করা যায়।
