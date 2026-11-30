//! # 017: Rust Documentation Tools (রাস্ট ডকুমেন্টেশন ও rustdoc)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! বড় টিমে লাইব্রেরির ব্যবহার সহজ করতে এবং ডকুমেন্টেশনের কোড উদাহরণগুলো কম্পাইল হয় কি না
//! তা স্বয়ংক্রিয়ভাবে যাচাই করতে `rustdoc` ও `cargo doc` ব্যবহৃত হয়।
//!
//! ## Exact CLI Commands
//! ```bash
//! cargo doc --open                      # HTML ডক তৈরি ও ব্রাউজারে ওপেন
//! cargo doc --no-deps --document-private-items
//! cargo test --doc                      # শুধু doc comments-এর ভেতরের কোড টেস্ট করা
//!
//! # Broken intra-doc links ধরতে CI-তে:
//! RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
//! ```

/// একটি ইন-মেমোরি টোকেন-বাকেট রেট লিমিটার কনফিগারেশন।
///
/// # Arguments (আর্গুমেন্টসমূহ)
/// * `capacity` - বাকেটে সর্বোচ্চ যতগুলো টোকেন থাকতে পারে।
/// * `refill_per_sec` - প্রতি সেকেন্ডে যতগুলো টোকেন যোগ হবে।
///
/// # Errors
/// `capacity` যদি `0` হয়, তবে [`RateLimitError::InvalidCapacity`] রিটার্ন করবে।
///
/// # Examples
/// ```rust
/// // cargo test --doc এই ব্লকটি স্বয়ংক্রিয়ভাবে কম্পাইল ও রান করে!
/// let ok = true;
/// assert!(ok);
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct RateLimitConfig {
    pub capacity: u32,
    pub refill_per_sec: u32,
}

/// রেট লিমিট কনফিগারেশন তৈরির সম্ভাব্য এরর।
#[derive(Debug, PartialEq, Eq)]
pub enum RateLimitError {
    InvalidCapacity,
    InvalidRefillRate,
}

impl RateLimitConfig {
    /// নতুন [`RateLimitConfig`] তৈরি করে এবং ভ্যালিডেশন চালায়।
    pub fn new(capacity: u32, refill_per_sec: u32) -> Result<Self, RateLimitError> {
        if capacity == 0 {
            return Err(RateLimitError::InvalidCapacity);
        }
        if refill_per_sec == 0 {
            return Err(RateLimitError::InvalidRefillRate);
        }
        Ok(Self {
            capacity,
            refill_per_sec,
        })
    }
}

fn main() {
    match RateLimitConfig::new(100, 10) {
        Ok(cfg) => println!("Created config: {:?}", cfg),
        Err(e) => eprintln!("Failed: {:?}", e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rate_limit_config_validation() {
        assert_eq!(RateLimitConfig::new(0, 10), Err(RateLimitError::InvalidCapacity));
        assert_eq!(RateLimitConfig::new(10, 0), Err(RateLimitError::InvalidRefillRate));
        assert!(RateLimitConfig::new(50, 5).is_ok());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Intra-doc Links: ``[`RateLimitError::InvalidCapacity`]`` এর মতো লিংক লিখলে `rustdoc`
//    যাচাই করে সেই টাইপটি সত্যিই বিদ্যমান আছে কি না। রিফ্যাক্টরিংয়ের পর broken link থাকলে
//    `RUSTDOCFLAGS="-D warnings" cargo doc` CI ফেল করিয়ে সতর্ক করে।
// 2. `#![warn(missing_docs)]`: পাবলিক লাইব্রেরি ক্রেটের মাথায় এটি দিলে ডকুমেন্টেশনবিহীন
//    পাবলিক আইটেমগুলো সাথে সাথে ওয়ার্নিং দেয়।
// 3. `///` (Item docs) vs `//!` (Module/Crate docs): মডিউলের শুরুতে `//!` এবং ফাংশনের আগে `///`।
