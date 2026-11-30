//! # Custom Error Enums - ডোমেইন-ভিত্তিক এরর ডিজাইন
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! বড় সার্ভিসে কেবল `String` এরর মেসেজ রিটার্ন করা খুব খারাপ অনুশীলন, কারণ কলার কোড স্ট্রিং পার্স
//! না করে বুঝতে পারে না ত্রুটিটি কোন ধরনের। **Custom Error Enum** ব্যবহার করলে প্রতিটি সম্ভাব্য
//! ব্যর্থতার কেস স্পষ্ট (Type-Safe) হয় এবং কলার `match` করে সঠিক অ্যাকশন (যেমন HTTP 400 vs 404 vs 500) নিতে পারে।
//!
//! ## Core Concepts:
//! 1. **Domain-Specific Variants**: ভ্যারিয়েন্টগুলোর নাম এমন হওয়া উচিত যা ব্যবসার লজিক প্রকাশ করে।
//! 2. **Data-Carrying Variants**: ত্রুটির সাথে সংশ্লিষ্ট মেটাডেটা (যেমন `user_id`, `field_name`, `max_limit`) রাখা।
//! 3. **`#[non_exhaustive]` Attribute**: লাইব্রেরি পাবলিক করলে ভবিষ্যতে নতুন এরর ভ্যারিয়েন্ট যোগ
//!    করার জন্য Breaking Change এড়াতে এটি ব্যবহৃত হয়।

use std::fmt;

/// একটি ই-কমার্স পেমেন্ট ও অর্ডার প্রসেসিং সার্ভিসের জন্য কাস্টম এরর Enum।
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive] // ভবিষ্যতে নতুন ভ্যারিয়েন্ট যোগ করলে কলারের কোড ভাঙবে না
pub enum PaymentError {
    /// ইউজারের ওয়ালেটে পর্যাপ্ত ব্যালেন্স নেই
    InsufficientFunds {
        available_cents: u64,
        required_cents: u64,
    },
    /// পেমেন্ট কার্ড মেয়াদোত্তীর্ণ বা ফরম্যাট ভুল
    InvalidCard { reason: &'static str },
    /// ফ্রড ডিটেকশন সিস্টেম লেনদেনটি আটকে দিয়েছে
    FraudSuspected { risk_score: u8 },
    /// থার্ড-পার্টি পেমেন্ট গেটওয়ে সাময়িকভাবে অনুপলব্ধ (Retryable)
    GatewayUnavailable,
}

impl PaymentError {
    /// হেল্পার মেথড: এই ত্রুটিটি কি স্বয়ংক্রিয়ভাবে Retry করা নিরাপদ?
    pub fn is_retryable(&self) -> bool {
        matches!(self, PaymentError::GatewayUnavailable)
    }

    /// HTTP স্ট্যাটাস কোডে ম্যাপ করার উদাহরণ (Microservice API Gateway-তে খুব প্রচলিত)
    pub fn http_status_code(&self) -> u16 {
        match self {
            PaymentError::InsufficientFunds { .. } => 402, // Payment Required
            PaymentError::InvalidCard { .. } => 400,       // Bad Request
            PaymentError::FraudSuspected { .. } => 403,    // Forbidden
            PaymentError::GatewayUnavailable => 503,       // Service Unavailable
        }
    }
}

impl fmt::Display for PaymentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PaymentError::InsufficientFunds {
                available_cents,
                required_cents,
            } => write!(
                f,
                "অপর্যাপ্ত ব্যালেন্স: আছে {} সেন্ট, প্রয়োজন {} সেন্ট",
                available_cents, required_cents
            ),
            PaymentError::InvalidCard { reason } => {
                write!(f, "অবৈধ কার্ড তথ্য: {}", reason)
            }
            PaymentError::FraudSuspected { risk_score } => {
                write!(f, "সন্দেহজনক লেনদেন আটকানো হয়েছে (Risk Score: {})", risk_score)
            }
            PaymentError::GatewayUnavailable => {
                write!(f, "পেমেন্ট গেটওয়ে সাময়িকভাবে সাড়া দিচ্ছে না")
            }
        }
    }
}

impl std::error::Error for PaymentError {}

/// পেমেন্ট প্রসেসিং ফাংশন যা ডোমেইন লজিক অনুযায়ী স্পষ্ট enum ভ্যারিয়েন্ট ফেরত দেয়।
fn process_payment(
    wallet_cents: u64,
    amount_cents: u64,
    card_number: &str,
    risk_score: u8,
) -> Result<String, PaymentError> {
    if card_number.len() != 16 || !card_number.chars().all(|c| c.is_ascii_digit()) {
        return Err(PaymentError::InvalidCard {
            reason: "কার্ড নম্বর অবশ্যই ১৬ ডিজিটের সংখ্যা হতে হবে",
        });
    }
    if risk_score >= 80 {
        return Err(PaymentError::FraudSuspected { risk_score });
    }
    if wallet_cents < amount_cents {
        return Err(PaymentError::InsufficientFunds {
            available_cents: wallet_cents,
            required_cents: amount_cents,
        });
    }
    if amount_cents == 999_999 {
        // গেটওয়ে ডাউন সিমুলেশন
        return Err(PaymentError::GatewayUnavailable);
    }

    Ok(format!("TXN_OK_{}_CENTS", amount_cents))
}

fn main() {
    println!("=== Custom Error Enums ডেমো ===");

    let test_cases = [
        (5000, 1200, "1234567812345678", 10),
        (500, 1200, "1234567812345678", 10),
        (5000, 1200, "1234-bad", 10),
        (5000, 1200, "1234567812345678", 92),
        (2_000_000, 999_999, "1234567812345678", 5),
    ];

    for (wallet, amount, card, risk) in test_cases {
        match process_payment(wallet, amount, card, risk) {
            Ok(txn) => println!("সফল: {}", txn),
            Err(err) => println!(
                "ব্যর্থ [HTTP {} | Retryable={}]: {}",
                err.http_status_code(),
                err.is_retryable(),
                err
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_payment_success() {
        let res = process_payment(5000, 2000, "1111222233334444", 10);
        assert_eq!(res, Ok(String::from("TXN_OK_2000_CENTS")));
    }

    #[test]
    fn test_insufficient_funds() {
        let err = process_payment(100, 500, "1111222233334444", 0).unwrap_err();
        assert_eq!(
            err,
            PaymentError::InsufficientFunds {
                available_cents: 100,
                required_cents: 500
            }
        );
        assert_eq!(err.http_status_code(), 402);
        assert!(!err.is_retryable());
    }

    #[test]
    fn test_gateway_unavailable_is_retryable() {
        let err = process_payment(2_000_000, 999_999, "1111222233334444", 0).unwrap_err();
        assert!(err.is_retryable());
        assert_eq!(err.http_status_code(), 503);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. কখনোই Error Enum-এ ইউজারকে দেখানোর মেসেজ ও ইন্টার্নাল ডিবাগ ডিটেইলস মিশিয়ে ফেলবেন না;
//    অর্থাৎ সংবেদনশীল ডেটা (যেমন SQL query বা card PAN) `Display` আউটপুটে প্রিন্ট করবেন না।
// ২. লাইব্রেরি ডিজাইনে `#[non_exhaustive]` ব্যবহার করলে কলারকে `_ => ...` আর্ম যোগ করতে হয়,
//    যা ভবিষ্যতে API-এর SemVer compatibility বজায় রাখতে সাহায্য করে।
// ৩. Enum-এর কোনো একটি ভ্যারিয়েন্ট যদি বিশাল হয় (যেমন ১০২৪ বাইট), তবে সেটি পুরো `Result`-এর
//    সাইজ বাড়িয়ে দেয়; এমন ক্ষেত্রে বড় পেলোডকে `Box<LargeDetails>`-এ রাখুন।
