//! # Test Doubles (Stubs, Spies, Fakes) in Rust
//! 
//! এই মডিউলে ডিপেনডেন্সি ইনজেকশন এবং টেস্ট ডাবল (Stub, Spy, Fake) প্যাটার্ন নিয়ে আলোচনা করা হয়েছে।
//!
//! ## Core Concepts:
//! 1. **Dependency Injection**: ট্রেইট (Trait) ব্যবহার করে কোডকে লুজলি কাপল্ড করা।
//! 2. **Stub/Fake**: ডাটাবেজ বা এক্সটার্নাল সার্ভিসের সিমুলেটেড ভার্সন যা টেস্টের গতি বাড়ায়।
//! 3. **Spy**: ফাংশন কতবার কল হয়েছে বা কী প্যারামিটার পাস হয়েছে তা ট্র্যাক করা।

pub trait Database {
    fn save(&mut self, key: &str, value: &str);
    fn get(&self, key: &str) -> Option<String>;
}

/// ফেক ডাটাবেজ (In-Memory Fake)
pub struct FakeDatabase {
    store: std::collections::HashMap<String, String>,
    pub save_count: usize, // Spy প্রপার্টি
}

impl FakeDatabase {
    pub fn new() -> Self {
        Self {
            store: std::collections::HashMap::new(),
            save_count: 0,
        }
    }
}

impl Database for FakeDatabase {
    fn save(&mut self, key: &str, value: &str) {
        self.store.insert(key.to_string(), value.to_string());
        self.save_count += 1;
    }

    fn get(&self, key: &str) -> Option<String> {
        self.store.get(key).cloned()
    }
}

pub struct UserService<D: Database> {
    db: D,
}

impl<D: Database> UserService<D> {
    pub fn new(db: D) -> Self {
        Self { db }
    }

    pub fn register_user(&mut self, username: &str, email: &str) {
        self.db.save(username, email);
    }

    pub fn get_email(&self, username: &str) -> Option<String> {
        self.db.get(username)
    }
}

fn main() {
    println!("=== Test Doubles Demo ===");
    let db = FakeDatabase::new();
    let mut service = UserService::new(db);
    service.register_user("alice", "alice@faang.com");
    println!("Email for alice: {:?}", service.get_email("alice"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_service_with_fake_db() {
        let db = FakeDatabase::new();
        let mut service = UserService::new(db);

        service.register_user("bob", "bob@faang.com");

        assert_eq!(service.get_email("bob"), Some("bob@faang.com".to_string()));
        // স্পাই প্যাটার্ন ভেরিফিকেশন
        assert_eq!(service.db.save_count, 1);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. **Traits for Testability**: ইন্টারফেসবদ্ধ কোড (Traits) ছাড়া মকিং করা কঠিন, তাই প্রোডাকশন কোডে ডিপেনডেন্সি ইনজেকশন প্যাটার্ন অনুসরণ করুন।
// 2. **Fakes over Mocks**: জটিল মকিং ফ্রেমওয়ার্কের চেয়ে সিম্পল ইন-মেমোরি ফেক (In-memory fakes) অনেক বেশি মেইনটেইনেবল এবং ফাস্ট।
