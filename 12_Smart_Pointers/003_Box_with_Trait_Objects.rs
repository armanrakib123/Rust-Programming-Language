//! # 003: Box with Trait Objects (`Box<dyn Trait>`)
//!
//! Rust-এ `Box<dyn Trait>` ব্যবহার করে Runtime Polymorphism (Dynamic Dispatch) করা হয়।
//! ভিন্ন ভিন্ন টাইপ যারা একই Trait implement করে, তাদেরকে একটি `Vec<Box<dyn Trait>>`-এ রাখা যায়।
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - Plugin systems, Middleware pipelines, Event handlers, এবং Error handling (`Box<dyn std::error::Error>`)-এ ব্যবহৃত হয়।
//! - Static dispatch (`impl Trait` / Generics) বনাম Dynamic dispatch (`dyn Trait`) এর trade-off বোঝা সিস্টেম ডিজাইনে অপরিহার্য।
//!
//! ## Memory Layout & Complexity:
//! - `Box<dyn Trait>` একটি **Fat Pointer** (2 * usize = 16 bytes on 64-bit):
//!   ১) Data pointer (Heap-এ থাকা আসল অবজেক্টের ঠিকানা)
//!   ২) vtable pointer (Virtual Method Table-এর ঠিকানা)
//! - Method call: vtable lookup-এর কারণে ১টি extra pointer indirection, সাধারণত inline হয় না।

use std::error::Error;
use std::fmt;

/// একটি পেমেন্ট প্রসেসর Trait (Object-Safe হতে হবে)।
trait PaymentProcessor {
    fn name(&self) -> &str;
    fn process(&self, amount_cents: u64) -> Result<String, Box<dyn Error>>;
}

struct StripeProcessor {
    api_key_prefix: String,
}

impl PaymentProcessor for StripeProcessor {
    fn name(&self) -> &str {
        "Stripe"
    }

    fn process(&self, amount_cents: u64) -> Result<String, Box<dyn Error>> {
        if amount_cents == 0 {
            // স্ট্রিং থেকে সরাসরি Box<dyn Error> তৈরি করা যায় (From<&str> for Box<dyn Error>)
            return Err("পেমেন্ট অ্যামাউন্ট শূন্য হতে পারে না".into());
        }
        Ok(format!(
            "[Stripe:{}] {} cents চার্জ সফল",
            self.api_key_prefix, amount_cents
        ))
    }
}

struct CryptoProcessor {
    network: String,
}

impl PaymentProcessor for CryptoProcessor {
    fn name(&self) -> &str {
        "Crypto"
    }

    fn process(&self, amount_cents: u64) -> Result<String, Box<dyn Error>> {
        if amount_cents < 100 {
            return Err(Box::new(CustomFeeError(amount_cents)));
        }
        Ok(format!(
            "[Crypto:{}] {} cents সেটেল হয়েছে",
            self.network, amount_cents
        ))
    }
}

#[derive(Debug)]
struct CustomFeeError(u64);

impl fmt::Display for CustomFeeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ন্যূনতম ১০০ সেন্ট প্রয়োজন, পাওয়া গেছে: {}", self.0)
    }
}

impl Error for CustomFeeError {}

/// Heterogeneous কালেকশনে সব প্রসেসর চালানো (Dynamic Dispatch)।
fn run_batch(processors: &[Box<dyn PaymentProcessor>], amount: u64) -> Vec<String> {
    processors
        .iter()
        .map(|p| match p.process(amount) {
            Ok(msg) => msg,
            Err(e) => format!("[{} ব্যর্থ] {}", p.name(), e),
        })
        .collect()
}

fn main() {
    // Fat pointer সাইজ যাচাই (16 bytes on 64-bit)
    println!(
        "Box<StripeProcessor> সাইজ: {} bytes, Box<dyn PaymentProcessor> সাইজ: {} bytes",
        std::mem::size_of::<Box<StripeProcessor>>(),
        std::mem::size_of::<Box<dyn PaymentProcessor>>()
    );

    let processors: Vec<Box<dyn PaymentProcessor>> = vec![
        Box::new(StripeProcessor {
            api_key_prefix: "sk_live".to_string(),
        }),
        Box::new(CryptoProcessor {
            network: "Ethereum".to_string(),
        }),
    ];

    for log in run_batch(&processors, 50) {
        println!("{}", log);
    }
    for log in run_batch(&processors, 500) {
        println!("{}", log);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_heterogeneous_processors() {
        let processors: Vec<Box<dyn PaymentProcessor>> = vec![
            Box::new(StripeProcessor {
                api_key_prefix: "sk_test".into(),
            }),
            Box::new(CryptoProcessor {
                network: "Base".into(),
            }),
        ];

        let results_small = run_batch(&processors, 50);
        assert!(results_small[0].contains("চার্জ সফল"));
        assert!(results_small[1].contains("Crypto ব্যর্থ"));

        let results_zero = run_batch(&processors, 0);
        assert!(results_zero[0].contains("Stripe ব্যর্থ"));
    }

    #[test]
    fn test_fat_pointer_double_width() {
        assert_eq!(
            std::mem::size_of::<Box<dyn PaymentProcessor>>(),
            2 * std::mem::size_of::<usize>()
        );
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. Object Safety (Dyn-compatibility): একটি Trait-এ যদি generic method (`fn foo<T>()`) বা `Self` রিটার্ন থাকে
//    (যেখানে `Self: Sized` নেই), তবে `Box<dyn Trait>` তৈরি করা যায় না।
// ২. Monomorphization (Generics) vs Dynamic Dispatch (`Box<dyn Trait>`):
//    Generics কোড সাইজ বাড়ায় (code bloat) কিন্তু compile-time inlining দেয়; `Box<dyn Trait>` বাইনারি ছোট রাখে।
// ৩. Async trait methods আগে সরাসরি object-safe ছিল না; production-এ অনেক সময় `async-trait` বা `Pin<Box<dyn Future>>` লাগে।
