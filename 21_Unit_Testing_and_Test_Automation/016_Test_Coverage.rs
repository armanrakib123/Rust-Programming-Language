//! # Test Coverage with Cargo-Tarpaulin
//! 
//! এই মডিউলে কোড কভারেজ (Code Coverage) রিপোর্ট জেনারেট করা এবং কভারেজ মেট্রিকস ট্র্যাকিং নিয়ে আলোচনা করা হয়েছে।
//!
//! ## CLI Commands (`cargo-tarpaulin`):
//! - `cargo install cargo-tarpaulin`
//! - `cargo tarpaulin --out Html` (HTML রিপোর্ট জেনারেট করার জন্য)
//! - `cargo tarpaulin --fail-under 80` (৮০% এর কম কভারেজ হলে 빌্ড ফেইল করানোর জন্য)
//!
//! ## Core Concepts:
//! 1. **Line Coverage**: কত শতাংশ লাইন টেস্ট হয়েছে।
//! 2. **Branch Coverage**: ডিসিশন ব্রাঞ্চগুলোর কতটুকু টেস্ট হয়েছে।

pub enum AccountType {
    Standard,
    Premium,
}

pub fn calculate_discount(acc_type: &AccountType, amount: f64) -> f64 {
    match acc_type {
        AccountType::Standard => {
            if amount > 100.0 {
                amount * 0.05
            } else {
                0.0
            }
        }
        AccountType::Premium => amount * 0.15,
    }
}

fn main() {
    println!("=== Test Coverage Demo ===");
    let discount = calculate_discount(&AccountType::Premium, 200.0);
    println!("Premium discount: {}", discount);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_premium_discount() {
        let d = calculate_discount(&AccountType::Premium, 100.0);
        assert_eq!(d, 15.0);
    }

    #[test]
    fn test_standard_discount_high() {
        let d = calculate_discount(&AccountType::Standard, 150.0);
        assert_eq!(d, 7.5);
    }

    #[test]
    fn test_standard_discount_low() {
        let d = calculate_discount(&AccountType::Standard, 50.0);
        assert_eq!(d, 0.0);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. **Coverage Illusion**: ১০০% কভারেজ মানেই কোড বাগ-মুক্ত নয়; এটি কেবল দেখায় কোন লাইনগুলো রান হয়েছে, লজিক্যাল কারেক্টনেস নয়।
// 2. **CI Enforcement**: প্রোডাকশন পাইপলাইনে মিনিমাম কভারেজ থ্রেশহোল্ড (যেমন ৮০%) এনফোর্স করা উচিত।
