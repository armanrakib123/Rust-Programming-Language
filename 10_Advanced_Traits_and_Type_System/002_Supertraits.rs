//! # Supertraits (সুপারট্রেইটস ও ট্রেইট ইনহেরিট্যান্স)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এ traditional OOP class inheritance নেই, কিন্তু Supertrait-এর মাধ্যমে
//!   একটি Trait অন্য একটি Trait-এর উপর নির্ভরশীলতা (prerequisite contract) প্রকাশ করতে পারে।
//! - Standard library-তে `Eq: PartialEq`, `Ord: Eq + PartialOrd`, `Copy: Clone` ইত্যাদি
//!   সবই Supertrait ডিজাইনের বাস্তব উদাহরণ।
//!
//! Core Concepts:
//! - `trait SubTrait: SuperTrait` মানে যে Type `SubTrait` implement করবে, তাকে অবশ্যই
//!   `SuperTrait`-ও implement করতে হবে।
//! - `SubTrait`-এর default method-এর ভেতর থেকে `SuperTrait`-এর method সরাসরি কল করা যায়।
//!
//! Time & Space Complexity:
//! - Static dispatch (generics) ব্যবহার করলে zero runtime cost (`O(1)` compile-time resolved)।

use std::fmt;

/// প্রথম সুপারট্রেইট: যেকোনো Serializable বা Loggable এনটিটি
pub trait Auditable {
    fn entity_id(&self) -> u64;
}

/// Supertrait syntax: `AuditLogEntry` implement করতে হলে অবশ্যই `fmt::Display` এবং `Auditable`
/// দুটোই implement করতে হবে।
pub trait AuditLogEntry: fmt::Display + Auditable {
    /// Supertrait-এর method (`self.entity_id()` ও `self` Display হিসেবে) ব্যবহার করে default implementation
    fn format_audit_record(&self, severity: &str) -> String {
        format!("[{}] entity_id={} | detail={}", severity, self.entity_id(), self)
    }
}

/// একটি পেমেন্ট ট্রানজ্যাকশন struct (Production microservice model)
#[derive(Debug, Clone)]
pub struct PaymentEvent {
    pub id: u64,
    pub amount_cents: u64,
    pub currency: String,
}

// প্রথমে Supertrait `fmt::Display` implement করা হলো
impl fmt::Display for PaymentEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Payment({} {})", self.amount_cents, self.currency)
    }
}

// দ্বিতীয় Supertrait `Auditable` implement করা হলো
impl Auditable for PaymentEvent {
    fn entity_id(&self) -> u64 {
        self.id
    }
}

// এখন Subtrait `AuditLogEntry` implement করা সম্ভব; না হলে compiler error দেবে!
impl AuditLogEntry for PaymentEvent {}

/// শুধু `T: AuditLogEntry` bound দিলেই আমরা `Display` এবং `Auditable`-এর সব সুবিধা পাই।
pub fn write_to_audit_stream<T: AuditLogEntry>(entry: &T) -> String {
    entry.format_audit_record("INFO")
}

fn main() {
    let payment = PaymentEvent {
        id: 9001,
        amount_cents: 4999,
        currency: String::from("USD"),
    };

    let record = write_to_audit_stream(&payment);
    println!("{}", record);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_supertrait_formatting() {
        let ev = PaymentEvent {
            id: 42,
            amount_cents: 1500,
            currency: String::from("BDT"),
        };
        assert_eq!(ev.entity_id(), 42);
        assert_eq!(
            ev.format_audit_record("WARN"),
            "[WARN] entity_id=42 | detail=Payment(1500 BDT)"
        );
    }

    #[test]
    fn test_generic_audit_stream() {
        let ev = PaymentEvent {
            id: 0,
            amount_cents: 0,
            currency: String::from("EUR"),
        };
        let out = write_to_audit_stream(&ev);
        assert!(out.contains("entity_id=0"));
        assert!(out.contains("Payment(0 EUR)"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Inheritance বনাম Composition/Contract: Supertrait মানে field inheritance নয়; এটি কেবল
//    একটি constraint বা capability requirement।
// 2. Diamond Problem এড়ানো: দুটি Supertrait-এ যদি একই নামের method থাকে, তবে Rust-এ
//    Fully Qualified Syntax (`<Self as TraitA>::method(self)`) ব্যবহার করে ambiguity দূর করা যায়।
// 3. API Design Tip: `std::error::Error: Debug + Display` হলো Google-style Rust API-তে
//    সবচেয়ে বেশি ব্যবহৃত Supertrait প্যাটার্ন।
