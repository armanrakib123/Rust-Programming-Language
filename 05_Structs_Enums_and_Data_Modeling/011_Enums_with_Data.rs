//! # 011: Enums with Associated Data (ডেটা বহনকারী ইনাম ও স্টেট মেশিন)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! C/C++-এ যদি একটি `union` ও আলাদা `enum tag` রাখা হয়, তবে ভুল tag-এর জন্য ভুল union field
//! পড়ার (Undefined Behavior) ঝুঁকি থাকে। Rust-এর **Enums with Data** (Tagged Unions) compiler-level-এ
//! নিশ্চিত করে যে আপনি কেবল বৈধ variant match করেই তার ভেতরের ডেটা পড়তে পারবেন!
//!
//! ## Core Concepts:
//! - প্রতিটি variant-এ সম্পূর্ণ ভিন্ন ভিন্ন type-এর data থাকতে পারে (যেমন `IpAddr::V4(u8, u8, u8, u8)`
//!   এবং `IpAddr::V6(String)`)।
//! - Ownership ও Borrowing: `match` করার সময় reference (`&enum_val`) নিলে ভেতরের ডেটা move না হয়ে
//!   স্বয়ংক্রিয়ভাবে borrow হয় (Match Ergonomics)।
//! - Network Protocol, Payment State, এবং AST (Abstract Syntax Tree) মডেলে এটি অপরিহার্য।

#[derive(Debug, PartialEq)]
enum PaymentStatus {
    Pending { initiated_at_ms: u64 },
    Authorized { auth_code: String, amount_cents: u64 },
    Captured { transaction_id: String, settled_cents: u64 },
    Failed { error_code: u16, reason: String },
}

impl PaymentStatus {
    fn describe(&self) -> String {
        // `&self` match করলে ভেতরের `String`গুলো move হয় না, `&String` হিসেবে borrow হয়!
        match self {
            PaymentStatus::Pending { initiated_at_ms } => {
                format!("Pending since {} ms", initiated_at_ms)
            }
            PaymentStatus::Authorized { auth_code, amount_cents } => {
                format!("Authorized {} cents (code: {})", amount_cents, auth_code)
            }
            PaymentStatus::Captured { transaction_id, settled_cents } => {
                format!("Captured {} cents (tx: {})", settled_cents, transaction_id)
            }
            PaymentStatus::Failed { error_code, reason } => {
                format!("Failed [{}]: {}", error_code, reason)
            }
        }
    }

    fn is_terminal(&self) -> bool {
        matches!(self, PaymentStatus::Captured { .. } | PaymentStatus::Failed { .. })
    }
}

fn main() {
    println!("=== 011: Enums with Associated Data ===");
    let flow = [
        PaymentStatus::Pending { initiated_at_ms: 1_700_000_000 },
        PaymentStatus::Authorized {
            auth_code: String::from("AUTH-991"),
            amount_cents: 4999,
        },
        PaymentStatus::Captured {
            transaction_id: String::from("TX-7788"),
            settled_cents: 4999,
        },
    ];

    for step in &flow {
        println!("{} | terminal? {}", step.describe(), step.is_terminal());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_payment_status_variants() {
        let p = PaymentStatus::Failed {
            error_code: 402,
            reason: String::from("Insufficient funds"),
        };
        assert!(p.is_terminal());
        assert!(p.describe().contains("402"));

        let pending = PaymentStatus::Pending { initiated_at_ms: 100 };
        assert!(!pending.is_terminal());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. C++-এর `std::variant<Pending, Authorized, ...>`-এর চেয়ে Rust-এর `enum` অনেক বেশি নিরাপদ ও
//    concise, কারণ `match` exhaustive check করে এবং `std::bad_variant_access` exception-এর ঝুঁকি নেই।
// 2. Common Pitfall: `match owned_enum` করলে যদি কোনো arm ভেতরের `String` move করে, তবে
//    পরে `owned_enum` আর ব্যবহার করা যায় না। কেবল পড়তে চাইলে `match &owned_enum` ব্যবহার করুন।
