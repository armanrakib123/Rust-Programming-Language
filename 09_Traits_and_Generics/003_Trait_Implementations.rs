//! # Trait Implementations - ট্রেইট ইমপ্লিমেন্টেশন, Blanket Impls এবং Coherence
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! Rust-এর কম্পাইলার যেকোনো মুহূর্তে **Coherence (Unambiguity)** নিশ্চিত করে—অর্থাৎ একটি টাইপের
//! জন্য একই ট্রেইটের দুটো ভিন্ন ইমপ্লিমেন্টেশন কখনোই থাকতে পারবে না (No conflicting impls)।
//! এছাড়া **Blanket Implementations** (একটি জেনেরিক শর্ত পূরণকারী সব টাইপের জন্য একবারে
//! ট্রেইট ইমপ্লিমেন্ট করা) হলো Rust-এর স্ট্যান্ডার্ড লাইব্রেরির সবচেয়ে শক্তিশালী কৌশলগুলোর একটি
//! (যেমন `impl<T: Display> ToString for T`)।
//!
//! ## Core Concepts:
//! 1. **Conditional Implementation**: `impl<T: Clone> MyTrait for Wrapper<T>` — কেবল ভেতরের
//!    `T` যদি `Clone` হয় তবেই `Wrapper<T>` ট্রেইটটি পাবে।
//! 2. **Blanket Implementation**: `impl<T: Summarize> PrintableJson for T`。
//! 3. **Coherence & Orphan Rule**: ডায়মন্ড প্রবলেম বা অসঙ্গতি এড়াতে কম্পাইলার গার্ড।

use std::fmt;

pub trait Summary {
    fn headline(&self) -> String;
}

/// একটি ট্রেইট যা আমরা যেকোনো `Summary` ইমপ্লিমেন্ট করা টাইপের জন্য Blanket Impl হিসেবে দেবো।
pub trait AuditJson {
    fn to_audit_json(&self) -> String;
}

/// Blanket Implementation: যেকোনো টাইপ `T` যদি `Summary + fmt::Debug` ইমপ্লিমেন্ট করে,
/// তবে সে স্বয়ংক্রিয়ভাবে `AuditJson` পেয়ে যাবে!
impl<T: Summary + fmt::Debug> AuditJson for T {
    fn to_audit_json(&self) -> String {
        format!(
            "{{\"headline\": \"{}\", \"debug\": \"{:?}\"}}",
            self.headline(),
            self
        )
    }
}

#[derive(Debug)]
struct IncidentTicket {
    id: u64,
    severity: &'static str,
    title: String,
}

impl Summary for IncidentTicket {
    fn headline(&self) -> String {
        format!("[SEV-{}] #{}: {}", self.severity, self.id, self.title)
    }
}

/// Conditional Trait Implementation: একটি জেনেরিক কন্টেইনার `Pair<T>`
struct Pair<T> {
    first: T,
    second: T,
}

/// `Pair<T>` সবসময়ের জন্য `new` মেথড রাখে
impl<T> Pair<T> {
    fn new(first: T, second: T) -> Self {
        Self { first, second }
    }
}

/// কিন্তু `Summary` কেবল তখনই ইমপ্লিমেন্ট হবে যখন ভেতরের `T` নিজেও `fmt::Display + PartialOrd`!
impl<T: fmt::Display + PartialOrd> Summary for Pair<T> {
    fn headline(&self) -> String {
        if self.first >= self.second {
            format!("সর্বোচ্চ: {} (অপরটি: {})", self.first, self.second)
        } else {
            format!("সর্বোচ্চ: {} (অপরটি: {})", self.second, self.first)
        }
    }
}

// লক্ষ্য করুন: Pair<T> যদি Debug হয় (অর্থাৎ T: Debug), এবং T: Display + PartialOrd হয়,
// তবে Pair<T> উপরের Blanket Impl-এর মাধ্যমে স্বয়ংক্রিয়ভাবে `AuditJson`-ও পেয়ে যাবে!
impl<T: fmt::Debug> fmt::Debug for Pair<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Pair")
            .field("first", &self.first)
            .field("second", &self.second)
            .finish()
    }
}

fn main() {
    println!("=== Trait Implementations & Blanket Impls ডেমো ===");

    let ticket = IncidentTicket {
        id: 404,
        severity: "1",
        title: String::from("Auth Service Latency Spike"),
    };

    // Blanket Impl থেকে পাওয়া মেথড কল!
    println!("Ticket Audit JSON:\n{}", ticket.to_audit_json());

    let scores = Pair::new(88, 95);
    println!("Pair Headline: {}", scores.headline());
    println!("Pair Audit JSON:\n{}", scores.to_audit_json());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blanket_implementation() {
        let ticket = IncidentTicket {
            id: 1,
            severity: "2",
            title: "Disk Full".into(),
        };
        let json = ticket.to_audit_json();
        assert!(json.contains("[SEV-2] #1: Disk Full"));
    }

    #[test]
    fn test_conditional_implementation() {
        let p = Pair::new(10, 25);
        assert!(p.headline().contains("সর্বোচ্চ: 25"));
        assert!(p.to_audit_json().contains("Pair"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. Blanket Implementation ব্যবহার করার সময় সতর্ক থাকুন: একবার `impl<T: TraitA> TraitB for T`
//    লিখলে, অন্য কেউ আর `TraitB` কোনো নির্দিষ্ট টাইপে ইমপ্লিমেন্ট করতে পারবে না যদি সেই টাইপ `TraitA`
//    ইমপ্লিমেন্ট করে (Coherence conflict)।
// ২. **Derive vs Manual Impl**: `#[derive(Debug, Clone, PartialEq)]` প্রতিটি জেনেরিক প্যারামিটার
//    `T`-তে অপ্রয়োজনীয় `T: Clone` শর্ত যোগ করে দেয়। অনেক সময় জেনেরিক স্ট্রাক্টে হাতে লিখে
//    `impl<T> Clone for MyArc<T>` লেখা ভালো যাতে ভেতরের `T` `Clone` না হলেও চলে!
