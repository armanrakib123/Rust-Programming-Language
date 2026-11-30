//! # Conversion Trait Design: `From`, `TryFrom`, `AsRef`, `Borrow`, `Deref` কখন কোনটি?
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - সিনিয়র Rust ইঞ্জিনিয়াররা API ডিজাইন করার সময় সবচেয়ে বেশি যে সিদ্ধান্তটি নেন তা হলো:
//!   "এখানে কি `&str`, `impl AsRef<str>`, `impl Into<String>`, নাকি `Cow<'a, str>` নেব?"
//! - ভুল choice নিলে অপ্রয়োজনীয় memory allocation (`.clone()`) বা অকারণ complex trait bounds তৈরি হয়।
//!
//! Core Decision Matrix:
//! 1. **Infallible value conversion** (ownership নেয়): `From` / `Into`
//! 2. **Fallible value conversion** (error হতে পারে): `TryFrom` / `TryInto`
//! 3. **Cheap view / reference conversion** (`&self -> &T`): `AsRef<T>` / `AsMut<T>`
//! 4. **Hash/Eq/Ord preserving lookup key**: `Borrow<Q>`
//! 5. **Smart pointer transparent dereferencing**: `Deref` / `DerefMut`
//! 6. **Conditional ownership (Borrow when clean, Allocate only when mutating)**: `Cow<'a, T>`
//!
//! Time & Space Complexity:
//! - `TryFrom` validated parsing `O(N)`; `Cow::Borrowed` `O(1)` zero-allocation!

use std::borrow::Cow;
use std::convert::TryFrom;

/// একটি Validated Port টাইপ: 0 পোর্ট অনুমোদিত নয়!
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NonZeroPort(u16);

#[derive(Debug, PartialEq, Eq)]
pub enum PortError {
    ZeroNotAllowed,
    OutOfRange,
}

/// Fallible conversion-এর জন্য `TryFrom` সঠিক পছন্দ (`From` নয়, কারণ এটি fail হতে পারে)
impl TryFrom<u32> for NonZeroPort {
    type Error = PortError;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        if value == 0 {
            Err(PortError::ZeroNotAllowed)
        } else if value > u16::MAX as u32 {
            Err(PortError::OutOfRange)
        } else {
            Ok(Self(value as u16))
        }
    }
}

impl NonZeroPort {
    pub fn get(self) -> u16 {
        self.0
    }
}

/// `Cow<'a, str>` ব্যবহার করে Zero-Allocation Normalization:
/// যদি string-এ কোনো whitespace না থাকে, তবে কোনো `String` allocate না করেই `&str` ফেরত দেবে!
/// আর trim করার দরকার হলেই কেবল নতুন `String` allocate করবে।
pub fn normalize_header_key<'a>(raw: &'a str) -> Cow<'a, str> {
    let trimmed = raw.trim();
    if trimmed.len() == raw.len() && !raw.bytes().any(|b| b.is_ascii_uppercase()) {
        Cow::Borrowed(raw) // Zero allocation!
    } else {
        Cow::Owned(trimmed.to_ascii_lowercase()) // Allocate only when needed
    }
}

fn main() {
    // TryFrom ব্যবহার
    println!("Port 8080: {:?}", NonZeroPort::try_from(8080));
    println!("Port 0: {:?}", NonZeroPort::try_from(0));
    println!("Port 70000: {:?}", NonZeroPort::try_from(70_000));

    // Cow ব্যবহার
    let clean = normalize_header_key("content-type");
    let dirty = normalize_header_key("  Content-Type  ");
    println!("Clean (Borrowed? {}): '{}'", matches!(clean, Cow::Borrowed(_)), clean);
    println!("Dirty (Owned? {}): '{}'", matches!(dirty, Cow::Owned(_)), dirty);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_try_from_port_boundaries() {
        assert_eq!(NonZeroPort::try_from(0), Err(PortError::ZeroNotAllowed));
        assert_eq!(NonZeroPort::try_from(65536), Err(PortError::OutOfRange));
        assert_eq!(NonZeroPort::try_from(443).map(|p| p.get()), Ok(443));
    }

    #[test]
    fn test_cow_avoids_allocation_on_clean_input() {
        let out_clean = normalize_header_key("x-request-id");
        assert!(matches!(out_clean, Cow::Borrowed("x-request-id")));

        let out_dirty = normalize_header_key(" X-Request-ID ");
        assert!(matches!(out_dirty, Cow::Owned(ref s) if s == "x-request-id"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. "Make Illegal States Unrepresentable": `NonZeroPort` তৈরি করে আমরা পুরো সিস্টেমে
//    নিশ্চিত করি যে একটি valid port কখনোই `0` হতে পারবে না।
// 2. `Cow<'a, str>` (Clone-on-Write) হাই-থ্রুপুট HTTP/gRPC parser-এ memory allocation
//    ৫০-৮০% পর্যন্ত কমিয়ে দেয় যখন বেশিরভাগ input আগে থেকেই normalized থাকে।
