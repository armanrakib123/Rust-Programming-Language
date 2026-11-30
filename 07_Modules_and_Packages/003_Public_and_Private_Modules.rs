//! # 003: Public & Private Modules (`pub`, `pub(crate)`, `pub(super)`, `pub(in path)`)
//!
//! এই ফাইলে Rust-এর সূক্ষ্ম Visibility Modifiers এবং Struct/Enum-এর Privacy নিয়ম আলোচনা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - একটি `pub struct`-এর fields বাই ডিফল্ট **private** থাকে! এতে **Constructor Pattern** ও
//!   Data Invariant (যেমন email অবশ্যই `@` ধারণ করবে) রক্ষা করা সম্ভব হয়।
//! - `pub(crate)` ব্যবহার করে internal helper-কে পুরো crate-এ ব্যবহারযোগ্য রাখা যায়, কিন্তু বাইরের crate-এর কাছে গোপন রাখা যায়।
//!
//! ## Visibility Levels:
//! - (কোনো modifier নেই): বর্তমান module ও তার descendants-এ দৃশ্যমান।
//! - `pub(super)`: শুধু parent module-এ দৃশ্যমান।
//! - `pub(crate)`: বর্তমান crate-এর যেকোনো জায়গায় দৃশ্যমান, তবে external crates-এর কাছে private।
//! - `pub`: সর্বত্র দৃশ্যমান (যদি parent modules-ও `pub` থাকে)।

pub mod auth {
    /// `pub struct`, কিন্তু `email` ও `password_hash` private (Invariant সুরক্ষা)
    #[derive(Debug)]
    pub struct UserAccount {
        pub username: String,     // Public field
        email: String,            // Private field
        password_hash: String,    // Private field
    }

    /// `pub enum`-এর সব variants স্বয়ংক্রিয়ভাবে public হয়!
    #[derive(Debug, PartialEq)]
    pub enum Role {
        Admin,
        Member,
        Guest,
    }

    impl UserAccount {
        /// Validated Constructor: private field সেট করার একমাত্র নিরাপদ পথ
        pub fn new(username: &str, email: &str, raw_password: &str) -> Result<Self, &'static str> {
            if !email.contains('@') {
                return Err("Invalid email format");
            }
            Ok(Self {
                username: username.to_string(),
                email: email.to_string(),
                password_hash: hash_secret(raw_password),
            })
        }

        pub fn email(&self) -> &str {
            &self.email
        }

        /// শুধু এই crate-এর ভেতরে internal debugging/auth check-এ ব্যবহারযোগ্য
        pub(crate) fn verify_internal_hash(&self, candidate: &str) -> bool {
            self.password_hash == hash_secret(candidate)
        }
    }

    /// শুধু parent module (`crate`) দেখতে পারবে
    pub(super) fn hash_secret(raw: &str) -> String {
        format!("sha256_sim_{}", raw.len() * 17)
    }
}

fn main() {
    let user = auth::UserAccount::new("tariq", "tariq@google.com", "my_pass_123")
        .expect("Valid account");

    println!("Username (pub field): {}", user.username);
    println!("Email (via getter): {}", user.email());
    println!("Password valid? {}", user.verify_internal_hash("my_pass_123"));

    // Enum variants সরাসরি public
    let role = auth::Role::Admin;
    println!("Role: {:?}", role);

    // Direct struct literal তৈরি করা যাবে না কারণ `email` ও `password_hash` private:
    // let bad = auth::UserAccount { username: "x".into(), email: "bad".into(), password_hash: "0".into() };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_struct_field_invariant_enforced() {
        assert!(auth::UserAccount::new("bob", "invalid_email", "123").is_err());
        let ok = auth::UserAccount::new("bob", "bob@meta.com", "secret").unwrap();
        assert!(ok.verify_internal_hash("secret"));
        assert!(!ok.verify_internal_hash("wrong"));
    }

    #[test]
    fn test_pub_super_accessible_in_parent() {
        assert_eq!(auth::hash_secret("abcd"), "sha256_sim_68");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Interview Question: `pub struct` এবং `pub enum`-এর visibility আচরণের মূল পার্থক্য কী?
//    উত্তর: `pub struct`-এর fields বাই ডিফল্ট **private**, কিন্তু `pub enum`-এর সব variants বাই ডিফল্ট **public**।
// 2. কোনো struct-এ একটিও private field থাকলে বাইরের module সরাসরি `StructName { ... }` দিয়ে সেটি
//    তৈরি করতে পারে না—ফলে `#[non_exhaustive]` বা private field দিয়ে Future-proof API বানানো যায়।
// 3. `pub(crate)` হলো library design-এ অন্যতম সেরা হাতিয়ার: internal architecture পরিবর্তন করলে SemVer breaking change হয় না!
