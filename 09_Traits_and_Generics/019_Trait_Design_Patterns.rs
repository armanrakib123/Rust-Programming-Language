//! # 019: Trait Design Patterns (ট্রেইট ডিজাইন প্যাটার্নস)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Idiomatic Rust library design-এ **Extension Traits**, **Marker Traits**, এবং **Sealed Traits**
//!   ব্যাপকভাবে ব্যবহৃত হয় (`itertools`, `tokio`, `serde`, `bytes` এর মতো crate-এ)।
//!
//! ## Core Concepts:
//! - **Extension Trait**: বিদ্যমান টাইপ (যেমন `Iterator` বা `str`) বাড়ে অতিরিক্ত helper method যোগ করা।
//! - **Marker Trait**: কোনো মেথড নেই, শুধু compile-time guarantee দেয় (যেমন `Send`, `Sync`, `Copy`)।
//! - **Sealed Trait**: বাইরের crate যাতে trait-টি implement করতে না পারে সেজন্য private module-এর supertrait ব্যবহার।

/// 1. Extension Trait: যেকোনো `&str`-এ `word_count()` মেথড যোগ করা।
pub trait StrExt {
    fn word_count(&self) -> usize;
}

impl StrExt for str {
    fn word_count(&self) -> usize {
        self.split_whitespace().count()
    }
}

/// 2. Sealed Trait Pattern: বাইরের কেউ `Sealed` module অ্যাক্সেস করতে পারবে না।
mod private {
    pub trait Sealed {}
    impl Sealed for u32 {}
    impl Sealed for u64 {}
}

pub trait SafePort: private::Sealed {
    fn is_privileged(&self) -> bool;
}

impl SafePort for u32 {
    fn is_privileged(&self) -> bool {
        *self < 1024
    }
}

impl SafePort for u64 {
    fn is_privileged(&self) -> bool {
        *self < 1024
    }
}

/// 3. Marker Trait: Compile-time-এ কেবল যাচাইকৃত config পাস করার নিশ্চয়তা।
pub trait Validated {}

pub struct ProductionConfig {
    pub workers: usize,
}
impl Validated for ProductionConfig {}

pub fn boot_server<C: Validated>(_cfg: &C) -> &'static str {
    "Server booted with validated config"
}

fn main() {
    let sentence = "Rust traits enable clean zero cost abstractions";
    println!("Word count: {}", sentence.word_count());
    println!("Port 80 privileged? {}", 80_u32.is_privileged());

    let cfg = ProductionConfig { workers: 8 };
    println!("{}", boot_server(&cfg));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extension_and_sealed_traits() {
        assert_eq!("hello rust world".word_count(), 3);
        assert!(443_u32.is_privileged());
        assert!(!8080_u64.is_privileged());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Sealed Trait কেন দরকার? Library-তে ভবিষ্যতে trait-এ breaking change ছাড়াই নতুন মেথড যোগ করতে
//    এবং ইনভ্যারিয়্যান্ট রক্ষা করতে Google/Rust API Guidelines-এ Sealed Trait ব্যবহার করা হয়।
// 2. Blanket `impl<T: SomeTrait> ExtTrait for T` দিয়ে একটি পুরো family-তে মেথড যোগ করা যায়।
