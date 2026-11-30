//! # 011: Crate Organization (Layered Architecture & Hexagonal / Clean Architecture)
//!
//! এই ফাইলে বড় Production Rust codebase-এ Crate ও Module কীভাবে সাজাতে হয় (Domain, Application, Infrastructure)
//! এবং Cyclic Dependency প্রতিরোধের কৌশল আলোচনা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - Google/FAANG codebase-এ Feature-ভিত্তিক বা Layered architecture ব্যবহার না করলে Compile Time বেড়ে যায়
//!   এবং Spaghetti dependency তৈরি হয়।
//! - Rust-এ দুটি module-এর মধ্যে trait/interface দিয়ে **Dependency Inversion** করা যায়।
//!
//! ## Recommended Production Crate Layout:
//! ```text
//! src/
//! ├── lib.rs             // Public API + re-exports
//! ├── domain/            // Pure business logic, Entities, Repository Traits (No DB/HTTP!)
//! │   ├── user.rs
//! │   └── repository.rs
//! ├── application/       // Use-cases (Domain traits-এর ওপর নির্ভরশীল)
//! │   └── register_user.rs
//! └── infrastructure/    // Postgres, Redis, HTTP adapters (Domain traits implement করে)
//!     └── in_memory_repo.rs
//! ```

/// ১. Domain Layer: কোনো framework বা database-এর ওপর নির্ভরশীল নয়
pub mod domain {
    #[derive(Debug, Clone, PartialEq)]
    pub struct User {
        pub id: u64,
        pub email: String,
    }

    /// Dependency Inversion Trait (Port)
    pub trait UserRepository {
        fn save(&mut self, user: User) -> Result<(), String>;
        fn find_by_email(&self, email: &str) -> Option<&User>;
    }
}

/// ২. Application Layer: Use-case শুধু `UserRepository` trait জানে, আসল DB জানে না
pub mod application {
    use crate::domain::{User, UserRepository};

    pub fn register_user<R: UserRepository>(
        repo: &mut R,
        id: u64,
        email: &str,
    ) -> Result<User, String> {
        if repo.find_by_email(email).is_some() {
            return Err(format!("Email '{}' already exists", email));
        }
        let user = User { id, email: email.to_string() };
        repo.save(user.clone())?;
        Ok(user)
    }
}

/// ৩. Infrastructure Layer: আসল storage adapter (এখানে In-Memory, Production-এ Postgres/SQLx)
pub mod infrastructure {
    use crate::domain::{User, UserRepository};
    use std::collections::HashMap;

    #[derive(Default)]
    pub struct InMemoryUserRepo {
        by_email: HashMap<String, User>,
    }

    impl UserRepository for InMemoryUserRepo {
        fn save(&mut self, user: User) -> Result<(), String> {
            self.by_email.insert(user.email.clone(), user);
            Ok(())
        }

        fn find_by_email(&self, email: &str) -> Option<&User> {
            self.by_email.get(email)
        }
    }
}

fn main() {
    let mut repo = infrastructure::InMemoryUserRepo::default();

    let u1 = application::register_user(&mut repo, 1, "dev@google.com").unwrap();
    println!("Registered: {:?}", u1);

    let dup = application::register_user(&mut repo, 2, "dev@google.com");
    println!("Duplicate registration attempt: {:?}", dup);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clean_architecture_flow() {
        let mut repo = infrastructure::InMemoryUserRepo::default();
        let u = application::register_user(&mut repo, 10, "a@b.com").unwrap();
        assert_eq!(u.id, 10);
        assert!(application::register_user(&mut repo, 11, "a@b.com").is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Static Dispatch (`R: UserRepository`) ব্যবহার করলে `dyn UserRepository`-এর মতো virtual call
//    overhead থাকে না—compiler monomorphization করে zero-cost abstraction দেয়!
// 2. Compile time কমানোর অন্যতম উপায় হলো একটি বিশাল crate-কে ছোট ছোট decoupled crates-এ ভাগ করা
//    (যেমন `domain`, `infra`, `api`) যাতে Cargo সেগুলো parallel-এ compile করতে পারে।
// 3. Domain layer-এ কখনো `sqlx`, `axum`, বা `tokio` dependency ঢোকাবেন না—এতে unit test millisecond-এ চলে!
