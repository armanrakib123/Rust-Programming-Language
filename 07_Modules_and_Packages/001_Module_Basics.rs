//! # 001: Module Basics (`mod`, Encapsulation & Module Tree)
//!
//! এই ফাইলে Rust-এর Module System-এর মৌলিক ধারণা, Module Tree এবং Encapsulation আলোচনা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - Google/Meta-তে লাখ লাখ লাইনের codebase-এ **Encapsulation** এবং পরিষ্কার **API Boundary** বজায় রাখতে Module System অপরিহার্য।
//! - Rust-এ বাই ডিফল্ট সবকিছু **private**—যা তথ্য লুকানো (Information Hiding) ও invariant রক্ষায় সাহায্য করে।
//!
//! ## Core Concepts:
//! - Crate Root (`src/main.rs` বা `src/lib.rs`) হলো Module Tree-এর root (`crate`)।
//! - একটি `mod` ব্লকের ভেতরে functions, structs, enums, constants এবং আরও nested `mod` থাকতে পারে।
//! - Sibling modules একে অপরের private items দেখতে পায় না, তবে **child module তার parent-এর private items দেখতে পায়!**

/// একটি Payment Gateway module-এর মৌলিক কাঠামো
mod payment_gateway {
    // Private helper function (বাইরে থেকে সরাসরি call করা যাবে না)
    fn sign_payload(amount_cents: u64) -> String {
        format!("SIG_{}", amount_cents * 31)
    }

    // Public API function
    pub fn charge_card(user_id: u64, amount_cents: u64) -> String {
        let signature = sign_payload(amount_cents);
        format!(
            "Charged user {} amount {} cents [{}]",
            user_id, amount_cents, signature
        )
    }

    // Child module: parent-এর private `sign_payload` দেখতে পায়!
    pub mod audit {
        pub fn preview_signature(amount_cents: u64) -> String {
            // `super` মানে parent module (`payment_gateway`)
            super::sign_payload(amount_cents)
        }
    }
}

fn main() {
    // Public function call করা যাচ্ছে
    let receipt = payment_gateway::charge_card(101, 4999);
    println!("{}", receipt);

    // Child module থেকে parent-এর private function ব্যবহারের প্রমাণ
    let sig = payment_gateway::audit::preview_signature(4999);
    println!("Audit preview signature: {}", sig);

    // payment_gateway::sign_payload(100); // <-- Compile Error: function `sign_payload` is private!
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_charge_card_includes_signature() {
        let out = payment_gateway::charge_card(7, 100);
        assert!(out.contains("user 7"));
        assert!(out.contains("SIG_3100"));
    }

    #[test]
    fn test_child_can_access_parent_private_item() {
        assert_eq!(payment_gateway::audit::preview_signature(10), "SIG_310");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Java/C++-এর বিপরীতে Rust-এ file system সরাসরি module তৈরি করে না; আপনাকে অবশ্যই `mod foo;`
//    লিখে compiler-কে জানাতে হবে।
// 2. একটি গুরুত্বপূর্ণ নিয়ম: Parent module কখনো child-এর private item access করতে পারে না, কিন্তু
//    Child module তার ancestor (parent)-এর সব private item access করতে পারে (একই file/crate-এ)।
// 3. `#[cfg(test)] mod tests`-ও একটি child module, তাই `use super::*;` লিখে private functions টেস্ট করা যায়!
