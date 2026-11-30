//! # Trait Objects and `dyn` (ট্রেইট অবজেক্ট ও ডায়নামিক ডিসপ্যাচ)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Heterogeneous collection (একই `Vec`-এ ভিন্ন ভিন্ন type রাখা) বা Plugin architecture
//!   তৈরি করতে Dynamic Dispatch (`dyn Trait`) অপরিহার্য।
//! - Static dispatch (Monomorphization) code size (binary bloat) বাড়ায়; অপরদিকে `dyn Trait`
//!   binary size ছোট রাখে, কিন্তু একটি pointer indirection (vtable lookup) যোগ করে।
//!
//! Core Concepts:
//! - `dyn Trait` হলো একটি Unsized / DST (Dynamically Sized Type); তাই একে সরাসরি Stack-এ রাখা যায় না।
//! - একে `&dyn Trait`, `&mut dyn Trait`, `Box<dyn Trait>`, বা `Arc<dyn Trait>` (Fat Pointer)
//!   হিসেবে ব্যবহার করতে হয়।
//! - Fat Pointer-এ দুটি pointer থাকে: (1) `data_ptr` (heap/stack data), (2) `vtable_ptr`।
//!
//! Time & Space Complexity:
//! - Memory overhead: প্রতিটি Trait Object pointer = 2 words (64-bit system-এ 16 bytes)।
//! - Call latency: vtable indirection (`O(1)` কিন্তু inline হয় না, branch prediction-এ সামান্য প্রভাব ফেলে)।

use std::mem::size_of;

/// নোটিফিকেশন পাঠানোর জন্য একটি Object-Safe Trait
pub trait Notifier {
    fn channel_name(&self) -> &'static str;
    fn send(&self, message: &str) -> Result<usize, String>;
}

pub struct EmailNotifier {
    pub recipient: String,
}

impl Notifier for EmailNotifier {
    fn channel_name(&self) -> &'static str {
        "Email"
    }

    fn send(&self, message: &str) -> Result<usize, String> {
        if message.is_empty() {
            return Err(String::from("Empty email message rejected"));
        }
        // বাস্তবে এখানে SMTP/API call হতো; এখানে sent byte count রিটার্ন করা হচ্ছে
        Ok(self.recipient.len() + message.len())
    }
}

pub struct SmsNotifier {
    pub phone: String,
}

impl Notifier for SmsNotifier {
    fn channel_name(&self) -> &'static str {
        "SMS"
    }

    fn send(&self, message: &str) -> Result<usize, String> {
        if message.len() > 160 {
            return Err(String::from("SMS exceeds 160 characters"));
        }
        Ok(message.len())
    }
}

/// Heterogeneous slice (`&[Box<dyn Notifier>]`) এর উপর দিয়ে সব চ্যানেলে broadcast করে।
pub fn broadcast_alert(notifiers: &[Box<dyn Notifier>], msg: &str) -> Vec<String> {
    let mut results = Vec::with_capacity(notifiers.len());
    for notifier in notifiers {
        // এখানে runtime-এ vtable থেকে সঠিক `send` ও `channel_name` resolve হয়
        match notifier.send(msg) {
            Ok(bytes) => results.push(format!("{}: sent {} bytes", notifier.channel_name(), bytes)),
            Err(e) => results.push(format!("{}: failed ({})", notifier.channel_name(), e)),
        }
    }
    results
}

fn main() {
    // একই Vec-এ EmailNotifier এবং SmsNotifier রাখা হয়েছে `Box<dyn Notifier>` দিয়ে
    let channels: Vec<Box<dyn Notifier>> = vec![
        Box::new(EmailNotifier {
            recipient: String::from("oncall@faang.example"),
        }),
        Box::new(SmsNotifier {
            phone: String::from("+8801700000000"),
        }),
    ];

    // Fat Pointer বনাম Thin Pointer-এর সাইজ প্রদর্শন
    println!("Thin pointer (&EmailNotifier) size: {} bytes", size_of::<&EmailNotifier>());
    println!("Fat pointer (&dyn Notifier) size: {} bytes", size_of::<&dyn Notifier>());

    let logs = broadcast_alert(&channels, "High CPU alert on prod-us-east-1!");
    for log in logs {
        println!("{}", log);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fat_pointer_size() {
        // 64-bit বা 32-bit যেকোনো আর্কিটেকচারে `dyn Trait` reference সাধারণ reference-এর দ্বিগুণ
        assert_eq!(size_of::<&dyn Notifier>(), 2 * size_of::<&EmailNotifier>());
    }

    #[test]
    fn test_heterogeneous_broadcast() {
        let channels: Vec<Box<dyn Notifier>> = vec![
            Box::new(EmailNotifier {
                recipient: String::from("a@b.com"),
            }),
            Box::new(SmsNotifier {
                phone: String::from("123"),
            }),
        ];
        let long_msg = "x".repeat(161);
        let logs = broadcast_alert(&channels, &long_msg);
        assert!(logs[0].contains("Email: sent"));
        assert!(logs[1].contains("SMS: failed"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Static (`impl Trait` / `<T: Trait>`) vs Dynamic (`dyn Trait`):
//    - Hot loop / performance-critical path-এ Static Dispatch ব্যবহার করুন (inlining + SIMD সম্ভব)।
//    - Plugin registry, GUI widgets, বা binary size কমাতে `dyn Trait` ব্যবহার করুন।
// 2. Ownership ও Heap Allocation: `Box<dyn Trait>` প্রতিটি element-এর জন্য আলাদা heap allocation করে।
//    যদি items stack-এ থাকে, তবে `&[&dyn Trait]` ব্যবহার করে zero-allocation polymorphism পাওয়া যায়।
