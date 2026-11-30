//! # 009: Library Crates (`src/lib.rs` & Documentation Tests)
//!
//! এই ফাইলে **Library Crate** (`lib.rs`) তৈরি, Binary crate থেকে তার ব্যবহার, এবং Doc Comments (`///`) ও
//! SemVer API ডিজাইনের নীতিমালা আলোচনা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - Production Rust-এ ব্যবসায়িক লজিক (Business Logic) সবসময় `src/lib.rs`-এ রাখা হয়, আর `src/main.rs`
//!   থাকে খুবই পাতলা (Thin wrapper: CLI args পড়া + `lib` call করা)।
//! - কারণ **Integration Tests (`tests/*.rs`)** এবং Benchmarks (`benches/*.rs`) শুধুমাত্র **Library Crate**
//!   ইম্পোর্ট করতে পারে, Binary Crate (`main.rs`) নয়!
//!
//! ## Typical `Cargo.toml` + Project Layout:
//! ```toml
//! [package]
//! name = "rate_limiter"
//! version = "0.1.0"
//! edition = "2021"
//! ```
//! ```text
//! rate_limiter/
//! ├── Cargo.toml
//! ├── src/
//! │   ├── lib.rs    <-- Library Crate Root (`rate_limiter` নামে পরিচিত)
//! │   └── main.rs   <-- Binary Crate (এখানে `use rate_limiter::TokenBucket;` লেখা যায়)
//! └── tests/
//!     └── integration_test.rs <-- শুধু `rate_limiter` (lib.rs) দেখতে পায়
//! ```

/// একটি Library Crate-এর অংশ হিসেবে পাবলিক API-এর উদাহরণ: Token Bucket Rate Limiter
pub mod rate_limiter {
    /// Fixed-capacity Token Bucket (Production API Gateway-তে ব্যবহৃত হয়)
    #[derive(Debug)]
    pub struct TokenBucket {
        capacity: u32,
        tokens: u32,
    }

    impl TokenBucket {
        /// নতুন TokenBucket তৈরি করে পূর্ণ capacity সহ
        pub fn new(capacity: u32) -> Self {
            Self {
                capacity,
                tokens: capacity,
            }
        }

        /// ১টি request-এর জন্য token নেওয়ার চেষ্টা করে
        pub fn allow_request(&mut self) -> bool {
            if self.tokens > 0 {
                self.tokens -= 1;
                true
            } else {
                false
            }
        }

        /// Bucket refill করে (capacity-র বেশি হবে না)
        pub fn refill(&mut self, amount: u32) {
            self.tokens = self.tokens.saturating_add(amount).min(self.capacity);
        }

        pub fn available_tokens(&self) -> u32 {
            self.tokens
        }
    }
}

// ধরে নিন এটি `src/main.rs` যা `rate_limiter` library crate ব্যবহার করছে:
fn main() {
    use rate_limiter::TokenBucket;

    let mut limiter = TokenBucket::new(3);
    for req_id in 1..=5 {
        let allowed = limiter.allow_request();
        println!("Request #{}: allowed={}", req_id, allowed);
    }
    limiter.refill(2);
    println!("After refill, available tokens: {}", limiter.available_tokens());
}

#[cfg(test)]
mod tests {
    use super::rate_limiter::TokenBucket;

    #[test]
    fn test_token_bucket_limits_and_refill() {
        let mut tb = TokenBucket::new(2);
        assert!(tb.allow_request());
        assert!(tb.allow_request());
        assert!(!tb.allow_request()); // 3rd request rejected

        tb.refill(10); // capacity-র বেশি হতে পারবে না
        assert_eq!(tb.available_tokens(), 2);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Google/FAANG Best Practice: একটি package-এ `src/lib.rs` ও `src/main.rs` উভয়ই থাকলে:
//    - সব core logic, structs, error types `src/lib.rs`-এ রাখুন।
//    - `src/main.rs` শুধু config/CLI লোড করে `my_crate::run()` কল করবে।
//    এতে unit tests, integration tests, benchmarks এবং ভবিষ্যতে অন্য crate-এ reuse করা সহজ হয়।
// 2. `cargo test` চালালে library crate-এর `///` doc-comment-এর ভেতরের Rust কোডগুলোও (Doctests) compile ও run হয়!
