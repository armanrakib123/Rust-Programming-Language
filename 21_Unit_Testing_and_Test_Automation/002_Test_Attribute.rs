//! # Test Attribute in Rust
//! 
//! এই মডিউলে `#[test]` এট্রিবিউট এবং এর সাথে সম্পর্কিত অন্যান্য এট্রিবিউট যেমন `#[should_panic]` এবং 
//! `#[ignore]` নিয়ে আলোচনা করা হয়েছে।
//!
//! ## Core Concepts:
//! 1. **`#[test]`**: এটি `rustc` এবং `cargo`-কে বলে দেয় যে এটি একটি টেস্ট ফাংশন।
//! 2. **`#[should_panic]`**: কোনো কোড এক্সিকিউট করার সময় যদি প্যানিক (Panic) করার কথা থাকে, তবে এটি ব্যবহৃত হয়।
//! 3. **`#[ignore]`**: দীর্ঘমেয়াদী বা সাময়িকভাবে কোনো টেস্ট স্কিপ করতে চাইলে এটি ব্যবহার করা হয় (`cargo test -- --ignored` দিয়ে রান করা যায়)।

/// ব্যাংক অ্যাকাউন্ট স্ট্রাক্ট
pub struct BankAccount {
    balance: i64,
}

impl BankAccount {
    pub fn new(initial_balance: i64) -> Self {
        if initial_balance < 0 {
            panic!("Initial balance cannot be negative");
        }
        Self { balance: initial_balance }
    }

    pub fn withdraw(&mut self, amount: i64) {
        if amount > self.balance {
            panic!("Insufficient funds for withdrawal");
        }
        self.balance -= amount;
    }

    pub fn balance(&self) -> i64 {
        self.balance
    }
}

fn main() {
    println!("=== Test Attribute Demo ===");
    let mut acc = BankAccount::new(1000);
    acc.withdraw(200);
    println!("Remaining balance: {}", acc.balance());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_account_creation() {
        // সঠিক ব্যালেন্স ইনিশিয়ালাইজেশন চেক
        let acc = BankAccount::new(500);
        assert_eq!(acc.balance(), 500);
    }

    #[test]
    #[should_panic(expected = "Initial balance cannot be negative")]
    fn test_negative_initial_balance_panics() {
        // নেগেটিভ ব্যালেন্স দিলে প্যানিক করা উচিত
        let _acc = BankAccount::new(-100);
    }

    #[test]
    #[should_panic(expected = "Insufficient funds")]
    fn test_overdraw_panics() {
        // ব্যালেন্সের বেশি তুলতে গেলে প্যানিক করা উচিত
        let mut acc = BankAccount::new(100);
        acc.withdraw(200);
    }

    #[test]
    #[ignore = "Slow integration or heavy benchmark test, run explicitly with --ignored"]
    fn test_heavy_computation() {
        // এটি সাধারণ `cargo test`-এ রান হবে না
        let sum: u64 = (0..1_000_000).sum();
        assert!(sum > 0);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. **`should_panic` specificity**: সবসময় `expected` মেসেজ প্যারামিটার ব্যবহার করুন যাতে অন্য কোনো কারণে প্যানিক হলে টেস্ট পাস না হয়ে যায়।
// 2. **Ignored Tests**: সিআই/সিডি পাইপলাইনে স্লো টেস্টগুলো যেন ভুলবশত এড়িয়ে যাওয়া না হয়, সেদিকে খেয়াল রাখুন।
