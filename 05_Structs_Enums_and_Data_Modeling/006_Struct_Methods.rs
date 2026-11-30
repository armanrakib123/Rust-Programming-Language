//! # 006: Struct Methods (`&self`, `&mut self`, `self` রিসিভার)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! Rust-এ `self`-এর তিনটি ভিন্ন receiver ফর্ম (`&self`, `&mut self`, `self`) Ownership Model-এর
//! সরাসরি প্রতিফলন। কোন মেথড কখন কোন receiver নেবে তা সঠিকভাবে ডিজাইন করতে পারা clean Rust
//! API-র অন্যতম গুরুত্বপূর্ণ দিক।
//!
//! ## Core Concepts:
//! - **`&self`** (`self: &Self`): Read-only access; অবজেক্ট move হয় না, একাধিকবার কল করা যায়।
//! - **`&mut self`** (`self: &mut Self`): In-place mutation; অবজেক্ট `mut` হতে হয়।
//! - **`self`** (`self: Self`): অবজেক্টের ownership **consume** করে (যেমন Builder `build()`,
//!   converter `into_bytes()`, বা one-time state transition `close()`)।
//! - **Automatic Referencing & Dereferencing**: `rect.area()` লিখলে Rust নিজেই `(&rect).area()` বা
//!   `(&mut rect).scale()` করে নেয় (`->` বনাম `.` বিভ্রান্তি নেই)।

#[derive(Debug, PartialEq)]
struct TokenBucket {
    capacity: u32,
    tokens: u32,
}

impl TokenBucket {
    fn new(capacity: u32) -> Self {
        Self {
            capacity,
            tokens: capacity,
        }
    }

    /// `&self`: কেবল অবস্থা পড়ে (Read-only)
    fn available(&self) -> u32 {
        self.tokens
    }

    /// `&mut self`: ভেতরের state পরিবর্তন করে (In-place mutation)
    fn try_consume(&mut self, amount: u32) -> bool {
        if self.tokens >= amount {
            self.tokens -= amount;
            true
        } else {
            false
        }
    }

    fn refill(&mut self, amount: u32) {
        self.tokens = (self.tokens + amount).min(self.capacity);
    }

    /// `self`: Ownership consume করে! একবার `into_remaining_capacity()` কল করলে `TokenBucket`
    /// আর ব্যবহার করা যাবে না—যেন রিসোর্সটি বন্ধ (finalize) হয়ে গেল।
    fn into_remaining(self) -> u32 {
        self.tokens
    }
}

fn main() {
    println!("=== 006: Struct Methods ===");
    let mut bucket = TokenBucket::new(10);

    println!("Initial tokens: {}", bucket.available());
    println!("Consume 4: {}", bucket.try_consume(4));
    println!("Consume 8: {}", bucket.try_consume(8));
    bucket.refill(5);
    println!("After refill(5): {}", bucket.available());

    let final_count = bucket.into_remaining(); // `bucket` এখানে moved!
    println!("Final consumed bucket tokens: {}", final_count);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_bucket_lifecycle() {
        let mut b = TokenBucket::new(5);
        assert!(b.try_consume(3));
        assert_eq!(b.available(), 2);
        assert!(!b.try_consume(3));
        b.refill(10); // Capped at capacity 5
        assert_eq!(b.into_remaining(), 5);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Naming Convention (Rust API Guidelines):
//    - `as_*` -> সস্তা reference-to-reference conversion (`&self -> &T`)
//    - `to_*` -> ব্যয়বহুল conversion (`&self -> Owned`)
//    - `into_*` -> Ownership consuming conversion (`self -> Owned`)
// 2. Method-এ `self` নিলে তা Builder pattern বা Type-state transition-এ দারুণ কাজে আসে, কারণ
//    একবার state বদলে গেলে পুরনো অবজেক্ট ব্যবহার করা compiler বন্ধ করে দেয় (prevent use-after-close)।
