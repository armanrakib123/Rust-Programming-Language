//! # `AsRef` ও `AsMut` Traits (`std::convert::{AsRef, AsMut}`)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Ergonomic এবং zero-cost Rust API ডিজাইনের ভিত্তি হলো `AsRef`।
//! - যেমন `std::fs::File::open<P: AsRef<Path>>(path: P)` নেয়, ফলে caller `String`, `&str`,
//!   `PathBuf`, `&Path` বা `OsString`—যেকোনোটি pass করতে পারে কোনো conversion boilerplate ছাড়াই।
//!
//! Core Concepts:
//! - `AsRef<T>`: একটি cheap reference-to-reference conversion (`&self -> &T`)।
//! - `AsMut<T>`: mutable reference conversion (`&mut self -> &mut T`)।
//! - Caution: `AsRef` auto-deref করে না এবং generic code-এ blanket impl সীমিত (যেমন `T` নিজে
//!   `AsRef<T>` implement করে না সবসময়; `&T` করে)।
//!
//! Time & Space Complexity:
//! - `O(1)` pointer/slice projection; কোনো memory allocation বা copy হয় না।

/// একটি Binary Frame buffer wrapper যা inner bytes-এ cheap read/write access দেয়
pub struct FrameBuffer {
    bytes: Vec<u8>,
}

impl FrameBuffer {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }
}

/// Read-only slice view দেওয়ার জন্য `AsRef<[u8]>`
impl AsRef<[u8]> for FrameBuffer {
    fn as_ref(&self) -> &[u8] {
        &self.bytes
    }
}

/// In-place mutation দেওয়ার জন্য `AsMut<[u8]>`
impl AsMut<[u8]> for FrameBuffer {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.bytes
    }
}

/// যেকোনো `AsRef<[u8]>` (যেমন `&[u8]`, `Vec<u8>`, `&str`, `[u8; 4]`, `FrameBuffer`)-এর
/// checksum হিসাব করার একটি ergonomic API।
pub fn simple_checksum<B: AsRef<[u8]>>(data: B) -> u32 {
    data.as_ref().iter().map(|&b| b as u32).sum()
}

/// In-place XOR masking করে যেকোনো mutable byte buffer-এ (`AsMut<[u8]>`)।
pub fn xor_mask<B: AsMut<[u8]>>(mut buffer: B, key: u8) {
    for byte in buffer.as_mut().iter_mut() {
        *byte ^= key;
    }
}

fn main() {
    let mut frame = FrameBuffer::new(vec![10, 20, 30]);
    println!("Initial checksum (FrameBuffer): {}", simple_checksum(&frame));
    println!("Checksum (&str): {}", simple_checksum("ABC"));
    println!("Checksum ([u8; 3]): {}", simple_checksum([1, 2, 3]));

    // AsMut ব্যবহার করে in-place modification
    xor_mask(&mut frame, 0xFF);
    println!("After XOR mask: {:?}", frame.as_ref());

    let mut raw_array = [1u8, 2, 3];
    xor_mask(&mut raw_array, 0x0F);
    println!("Raw array masked: {:?}", raw_array);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_as_ref_multiple_types() {
        let fb = FrameBuffer::new(vec![1, 2, 3, 4]);
        assert_eq!(simple_checksum(&fb), 10);
        assert_eq!(simple_checksum(vec![1, 2, 3, 4]), 10);
        assert_eq!(simple_checksum(&[1u8, 2, 3, 4][..]), 10);
    }

    #[test]
    fn test_as_mut_in_place_roundtrip() {
        let mut fb = FrameBuffer::new(vec![0xAA, 0x55]);
        xor_mask(&mut fb, 0xFF);
        assert_eq!(fb.as_ref(), &[0x55, 0xAA]);
        xor_mask(&mut fb, 0xFF);
        assert_eq!(fb.as_ref(), &[0xAA, 0x55]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Monomorphization Bloat Warning: `<P: AsRef<Path>>` ব্যবহার করলে caller-ভেদে একাধিক
//    function copy তৈরি হয়। বড় ফাংশনে Google-এর Rust style অনুযায়ী outer wrapper-এ generic
//    রেখে ভেতরে non-generic helper (`fn inner(path: &Path)`) কল করা উচিত!
// 2. `AsRef` কখনো panic বা expensive allocation করবে না—এটি O(1) হওয়া উচিত।
