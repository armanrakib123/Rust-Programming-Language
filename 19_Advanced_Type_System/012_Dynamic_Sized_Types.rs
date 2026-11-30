//! # 012: Dynamically Sized Types (DST — `str`, `[T]`, `dyn Trait`)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - যেসব টাইপের আকার compile-time-এ জানা যায় না (যেমন `str`, `[u8]`, `dyn Display`) তাদের
//!   **DST (Dynamically Sized Types)** বা Unsized Types বলে।
//! - DST-কে সরাসরি stack variable হিসেবে রাখা যায় না; সর্বদা **Fat Pointer** (`&str`, `&[u8]`,
//!   `Box<dyn Trait>`, `Arc<str>`) হিসেবে ধরতে হয়!

use std::mem::size_of;

/// Generic function যা `Sized` এবং `!Sized` (`str`, `[u8]`) উভয়ই গ্রহণ করে (`T: ?Sized`)!
pub fn debug_any<T: std::fmt::Debug + ?Sized>(val: &T) -> String {
    format!("{:?}", val)
}

fn main() {
    // Thin pointer = 8 bytes (64-bit), Fat pointer (&str, &[u8], &dyn Debug) = 16 bytes!
    println!("size_of::<&u8>() = {}", size_of::<&u8>());
    println!("size_of::<&str>() = {}", size_of::<&str>());
    println!("size_of::<&[i32]>() = {}", size_of::<&[i32]>());
    println!("size_of::<&dyn std::fmt::Debug>() = {}", size_of::<&dyn std::fmt::Debug>());

    let s: &str = "DST example";
    println!("{}", debug_any(s));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fat_pointer_sizes() {
        assert_eq!(size_of::<&str>(), 2 * size_of::<usize>());
        assert_eq!(size_of::<&[u8]>(), 2 * size_of::<usize>());
        assert_eq!(size_of::<&u8>(), size_of::<usize>());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Fat Pointer = (Data Pointer + Metadata): `&[T]`-এর ক্ষেত্রে metadata হলো `len`,
//    আর `&dyn Trait`-এর ক্ষেত্রে metadata হলো `vtable` pointer!
