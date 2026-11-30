//! # Mocking with Mockall in Rust
//! 
//! এই মডিউলে `mockall` ক্রেট ব্যবহার করে রিয়েলিস্টিক মক অবজেক্ট তৈরি এবং এক্সপেক্টেশন সেট করার পদ্ধতি দেখানো হয়েছে।
//!
//! ## Cargo.toml Dependencies:
//! ```toml
//! [dev-dependencies]
//! mockall = "0.12"
//! ```
//!
//! ## Core Concepts:
//! 1. **`#[automock]`**: ট্রেইটের ওপর মক কোড জেনারেট করে।
//! 2. **Expectations**: মেথড কতবার কল হবে (`expect_method().times(1)`), কী আর্গুমেন্ট নেবে ইত্যাদি ডিফাইন করা।

use mockall::*;
use mockall::predicate::*;

#[automock]
pub trait PaymentGateway {
    fn charge(&self, amount: u32, currency: &str) -> Result<String, String>;
}

pub struct OrderProcessor<P: PaymentGateway> {
    gateway: P,
}

impl<P: PaymentGateway> OrderProcessor<P> {
    pub fn new(gateway: P) -> Self {
        Self { gateway }
    }

    pub fn checkout(&self, amount: u32) -> Result<String, String> {
        self.gateway.charge(amount, "USD")
    }
}

fn main() {
    println!("=== Mockall Demo (Check cargo test for mock execution) ===");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_checkout_success() {
        // মক পেমেন্ট গেটওয়ে তৈরি
        let mut mock_gateway = MockPaymentGateway::new();

        // এক্সপেক্টেশন সেটআপ: charge মেথড ঠিক ১ বার কল হবে এবং "TXN-12345" রিটার্ন করবে
        mock_gateway
            .expect_charge()
            .with(eq(100), eq("USD"))
            .times(1)
            .returning(|_, _| Ok("TXN-12345".to_string()));

        let processor = OrderProcessor::new(mock_gateway);
        let result = processor.checkout(100);

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "TXN-12345");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. **Over-mocking**: অতিরিক্ত মকিং কোডকে ফ্রাজাইল (Fragile) করে তোলে; শুধুমাত্র এক্সটার্নাল বাউন্ডারি বা স্লো সিস্টেমের জন্য মক ব্যবহার করুন।
// 2. **Mockall Macro Overhead**: `#[automock]` অনেক সময় কম্পাইলেশন টাইম বাড়িয়ে দিতে পারে, তাই সাবধানে ব্যবহার করুন।
