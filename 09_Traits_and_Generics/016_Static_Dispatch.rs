//! # 016: Static Dispatch (স্ট্যাটিক ডিসপ্যাচ)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Google, High-Frequency Trading (HFT), Game Engines এবং Systems Programming-এ Rust-এর
//!   **Zero-Cost Abstraction** পাওয়ার মূল কারণ হলো Static Dispatch (Monomorphization)।
//!
//! ## Core Concepts:
//! - Generic (`fn foo<T: Trait>(x: &T)`) বা `impl Trait` (`fn foo(x: &impl Trait)`) ব্যবহার করলে
//!   compiler compile-time-এ প্রতিটি concrete টাইপের জন্য আলাদা মেশিন কোড তৈরি করে।
//! - কোনো vtable lookup নেই এবং compiler পুরো ফাংশনকে **inline** ও vectorize করতে পারে।

pub trait Hasher {
    fn hash_bytes(&self, data: &[u8]) -> u64;
}

pub struct Fnv1aHasher;
impl Hasher for Fnv1aHasher {
    #[inline]
    fn hash_bytes(&self, data: &[u8]) -> u64 {
        let mut hash: u64 = 0xcbf29ce484222325;
        for &b in data {
            hash ^= b as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
        hash
    }
}

pub struct SumHasher;
impl Hasher for SumHasher {
    #[inline]
    fn hash_bytes(&self, data: &[u8]) -> u64 {
        data.iter().map(|&b| b as u64).sum()
    }
}

/// Static dispatch: compiler `Fnv1aHasher` ও `SumHasher`-এর জন্য আলাদা specialized ভার্সন তৈরি করবে।
pub fn compute_bucket<H: Hasher>(hasher: &H, key: &str, num_buckets: usize) -> usize {
    (hasher.hash_bytes(key.as_bytes()) as usize) % num_buckets
}

fn main() {
    let fnv = Fnv1aHasher;
    let sum = SumHasher;

    println!("FNV bucket: {}", compute_bucket(&fnv, "user_123", 16));
    println!("Sum bucket: {}", compute_bucket(&sum, "user_123", 16));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_static_dispatch_hashers() {
        let fnv = Fnv1aHasher;
        let sum = SumHasher;
        assert_ne!(fnv.hash_bytes(b"abc"), sum.hash_bytes(b"abc"));
        assert!(compute_bucket(&fnv, "test", 8) < 8);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Trade-off (Monomorphization Bloat): যদি একটি বড় generic ফাংশন 50টি আলাদা টাইপ দিয়ে কল করা হয়,
//    তবে binary-তে 50টি কপি তৈরি হয়, যা compile time এবং instruction cache (I-cache) pressure বাড়ায়।
// 2. Hybrid Pattern (Thin Generic Wrapper): Generic wrapper শুধু টাইপ-চেক করে, আর ভেতরের ভারী কাজটি
//    একটি non-generic helper ফাংশনে delegate করে — এতে speed ও binary size দুটোই ভালো থাকে।
