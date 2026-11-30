//! # 008: Module Files (Multi-File Project Layout & Rust 2018+ Style)
//!
//! এই ফাইলে Multi-file Rust project-এর folder structure, modern vs legacy module files,
//! এবং executable উদাহরণ দেওয়া হয়েছে। (ফাইলটি `rustc` দিয়ে সরাসরি compile ও run করা যাবে)।
//!
//! ## Multi-File Structure (Modern Rust 2018/2021 Style - Recommended):
//! ```text
//! my_service/
//! ├── Cargo.toml
//! └── src/
//!     ├── main.rs            // এখানে থাকবে: `mod routes; mod models;`
//!     ├── models.rs          // এখানে থাকবে: `pub mod user; pub mod order;` অথবা `pub mod user;`
//!     ├── models/
//!     │   ├── user.rs        // `models.rs` থেকে লোড হবে
//!     │   └── order.rs
//!     └── routes.rs          // `main.rs` থেকে লোড হবে
//! ```
//!
//! ## Legacy Style (Rust 2015 - সাধারণত নতুন প্রোজেক্টে এড়িয়ে চলা হয়):
//! ```text
//! src/models/mod.rs   <-- আধুনিক প্রোজেক্টে এর বদলে `src/models.rs` ব্যবহার করুন!
//! src/models/user.rs
//! ```
//!
//! ## `src/main.rs` ও `src/models.rs`-এ কী লেখা থাকে?
//! ```rust,ignore
//! // src/main.rs:
//! mod models;
//! mod routes;
//! fn main() {
//!     let u = models::user::User::new("Amina");
//!     routes::health_check();
//! }
//!
//! // src/models.rs:
//! pub mod user;
//! pub mod order;
//! ```

// এক ফাইলের ভেতরে ওই Multi-file কাঠামোর executable simulation:
mod models {
    pub mod user {
        #[derive(Debug, PartialEq)]
        pub struct User {
            pub name: String,
        }
        impl User {
            pub fn new(name: &str) -> Self {
                Self { name: name.to_string() }
            }
        }
    }

    pub mod order {
        pub fn summary(id: u64) -> String {
            format!("Order#{}", id)
        }
    }
}

mod routes {
    use crate::models::user::User;

    pub fn greet_endpoint(user: &User) -> String {
        format!("200 OK: Welcome, {}!", user.name)
    }
}

fn main() {
    let u = models::user::User::new("Amina");
    println!("{}", routes::greet_endpoint(&u));
    println!("Order ref: {}", models::order::summary(77));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multi_module_interaction() {
        let u = models::user::User::new("Sajib");
        assert_eq!(routes::greet_endpoint(&u), "200 OK: Welcome, Sajib!");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Common Beginner Mistake: একটি নতুন ফাইল `src/utils.rs` তৈরি করেই অন্য ফাইলে `use crate::utils;`
//    লিখলে compiler error দেবে! আগে crate root (`main.rs` বা `lib.rs`)-এ `mod utils;` ডিক্লেয়ার করতে হবে।
// 2. কোনোভাবেই দুটি আলাদা জায়গায় `mod utils;` লিখবেন না—তাতে module-টি দুবার compile হয়ে যাবে এবং
//    types mismatch হবে! `mod utils;` একবারই declare করুন, আর বাকি সব জায়গায় `use crate::utils;` লিখুন।
