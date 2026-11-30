//! # 001: Zero-Sized Types (ZST — মেমোরি খরচ শূন্য বাইট!)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এ কোনো টাইপের size `0` হতে পারে (যেমন `()`, `[u8; 0]`, Unit Struct `struct Marker;`,
//!   `PhantomData<T>`)।
//! - `HashSet<T>` আসলে `HashMap<T, ()>` — value-তে ZST `()` থাকায় কোনো অতিরিক্ত heap মেমোরি বা CPU
//!   কপি খরচ হয় না!

use std::collections::HashMap;
use std::mem::size_of;

pub struct ReadOnly;
pub struct ReadWrite;

#[derive(Debug)]
pub struct UnitToken;

fn main() {
    println!("size_of::<()>() = {}", size_of::<()>());
    println!("size_of::<UnitToken>() = {}", size_of::<UnitToken>());
    println!("size_of::<[u64; 0]>() = {}", size_of::<[u64; 0]>());

    // Vec<UnitToken> কখনোই heap allocation করে না, তবুও len() ও Iterator কাজ করে!
    let mut zst_vec = Vec::with_capacity(1_000_000);
    zst_vec.push(UnitToken);
    zst_vec.push(UnitToken);
    println!("ZST Vec len={}, capacity={}", zst_vec.len(), zst_vec.capacity());

    let mut set_as_map: HashMap<&str, ()> = HashMap::new();
    set_as_map.insert("google", ());
    println!("Contains key: {}", set_as_map.contains_key("google"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zst_sizes() {
        assert_eq!(size_of::<()>(), 0);
        assert_eq!(size_of::<UnitToken>(), 0);
        assert_eq!(size_of::<Result<(), u32>>(), size_of::<Option<u32>>());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `Vec<ZST>`-এর `capacity()` সবসময় `usize::MAX` হয় এবং এটি `alloc()` কলই করে না!
// 2. ZST-কে টাইপ সিস্টেমে state marker (Typestate pattern) হিসেবে ব্যবহার করলে zero runtime cost হয়।
