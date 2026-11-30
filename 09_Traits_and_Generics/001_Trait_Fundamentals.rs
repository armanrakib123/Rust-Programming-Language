//! # Trait Fundamentals - Rust-এ Behavior Abstraction-এর মূল ভিত্তি
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! C++-এর Virtual Inheritance বা Java-র Interface-এর মতো OOP ইনহেরিট্যান্স Rust-এ নেই।
//! এর বদলে Rust **Composition over Inheritance** এবং **Traits** ব্যবহার করে। Trait হলো
//! এক ধরনের **Capability Contract** (একটি টাইপ কী করতে পারে), যা **Zero-Cost Abstraction**
//! নিশ্চিত করে এবং কম্পাইল টাইমে টাইপ-সেফটি দেয়।
//!
//! ## Core Concepts:
//! 1. **Shared Behavior**: সম্পূর্ণ ভিন্ন ভিন্ন স্ট্রাক্ট (যেমন `EmailNotifier` এবং `SmsNotifier`)
//!    একই `Notifier` ট্রেইট ইমপ্লিমেন্ট করতে পারে।
//! 2. **Decoupling**: বিজনেস লজিক কংক্রিট টাইপের বদলে ট্রেইটের ওপর নির্ভর করে (Dependency Inversion Principle)।
//! 3. **Static vs Dynamic**: ট্রেইট কম্পাইল টাইমে Monomorphization (Generics) এবং রানটাইমে
//!    Dynamic Dispatch (`dyn Trait`)—উভয়ই সাপোর্ট করে।

/// একটি নোটিফিকেশন পাঠানোর ক্ষমতার চুক্তি (Trait)।
pub trait Notifier {
    /// প্রতিটি ইমপ্লিমেন্টরকে অবশ্যই এই মেথডটি প্রদান করতে হবে।
    fn send(&self, recipient: &str, message: &str) -> Result<String, String>;

    /// ট্রেইট ইমপ্লিমেন্টরের নাম জানার জন্য।
    fn channel_name(&self) -> &'static str;
}

struct EmailNotifier {
    smtp_server: String,
}

impl Notifier for EmailNotifier {
    fn send(&self, recipient: &str, message: &str) -> Result<String, String> {
        if !recipient.contains('@') {
            return Err(format!("অবৈধ ইমেইল ঠিকানা: {}", recipient));
        }
        Ok(format!(
            "[SMTP: {}] ইমেইল পাঠানো হয়েছে {} কে: '{}'",
            self.smtp_server, recipient, message
        ))
    }

    fn channel_name(&self) -> &'static str {
        "Email"
    }
}

struct SmsNotifier {
    provider: String,
}

impl Notifier for SmsNotifier {
    fn send(&self, recipient: &str, message: &str) -> Result<String, String> {
        if recipient.len() < 6 {
            return Err(format!("অবৈধ ফোন নম্বর: {}", recipient));
        }
        Ok(format!(
            "[SMS: {}] মেসেজ পাঠানো হয়েছে {} নম্বরে: '{}'",
            self.provider, recipient, message
        ))
    }

    fn channel_name(&self) -> &'static str {
        "SMS"
    }
}

/// ডিকাপলড সার্ভিস ফাংশন: এটি জানেই না ভেতরে Email নাকি SMS চলছে—এটি কেবল `Notifier` ট্রেইট চেনে!
fn broadcast_alert<N: Notifier>(notifier: &N, target: &str, alert_msg: &str) -> Result<String, String> {
    println!("চ্যানেল '{}' ব্যবহার করে অ্যালার্ট পাঠানো হচ্ছে...", notifier.channel_name());
    notifier.send(target, alert_msg)
}

fn main() {
    println!("=== Trait Fundamentals ডেমো ===");

    let email = EmailNotifier {
        smtp_server: String::from("smtp.google.com"),
    };
    let sms = SmsNotifier {
        provider: String::from("Twilio"),
    };

    println!("{:?}", broadcast_alert(&email, "dev@company.com", "CPU > 90%"));
    println!("{:?}", broadcast_alert(&sms, "+8801711000000", "DB Failover!"));
    println!("{:?}", broadcast_alert(&email, "invalid_email", "Test"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_email_notifier() {
        let email = EmailNotifier {
            smtp_server: "smtp.test".into(),
        };
        assert!(broadcast_alert(&email, "a@b.com", "hi").is_ok());
        assert!(broadcast_alert(&email, "bad", "hi").is_err());
    }

    #[test]
    fn test_sms_notifier() {
        let sms = SmsNotifier {
            provider: "MockSMS".into(),
        };
        assert!(broadcast_alert(&sms, "017123456", "otp").is_ok());
        assert!(broadcast_alert(&sms, "123", "otp").is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. Rust-এ Trait কেবল Struct/Enum-এই নয়, প্রিমিটিভ টাইপ (`i32`, `str`), টিউপল, এমনকি
//    ফাংশন পয়েন্টার ও ক্লোজারেও ইমপ্লিমেন্ট করা যায়।
// ২. OOP ইনহেরিট্যান্সের মতো ডেটা ফিল্ড (state) Trait-এ রাখা যায় না; Trait কেবল behavior (methods,
//    associated types, associated constants) নির্ধারণ করে।
// ৩. **Orphan Rule**: আপনি কেবল তখনই একটি Trait কোনো Type-এ ইমপ্লিমেন্ট করতে পারবেন যখন অন্তত
//    Trait অথবা Type-টির যেকোনো একটি আপনার নিজের crate-এ তৈরি করা হয়েছে।
