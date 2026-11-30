//! # 013: Alignment and Padding (অ্যালাইনমেন্ট ও প্যাডিং)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - CPU unaligned memory access করলে performance drop করে (বা কিছু CPU-তে hardware fault হয়)।
//! - `#[repr(packed)]` ও `#[repr(align(N))]` লো-লেভেল নেটওয়ার্কিং ও cache-line tuning-এ ব্যবহৃত হয়।

use std::mem::{align_of, offset_of, size_of};

#[repr(C)]
struct PacketHeader {
    version: u8,
    flags: u16,
    seq: u32,
}

#[repr(align(64))]
struct CacheAlignedBlock {
    counter: u64,
}

fn main() {
    println!(
        "PacketHeader: size={}, align={}, offsets=({}, {}, {})",
        size_of::<PacketHeader>(),
        align_of::<PacketHeader>(),
        offset_of!(PacketHeader, version),
        offset_of!(PacketHeader, flags),
        offset_of!(PacketHeader, seq),
    );
    println!("CacheAlignedBlock size: {}, align: {}", size_of::<CacheAlignedBlock>(), align_of::<CacheAlignedBlock>());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alignment_and_offsets() {
        assert_eq!(offset_of!(PacketHeader, version), 0);
        assert_eq!(offset_of!(PacketHeader, flags), 2);
        assert_eq!(offset_of!(PacketHeader, seq), 4);
        assert_eq!(size_of::<PacketHeader>(), 8);
        assert_eq!(align_of::<CacheAlignedBlock>(), 64);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `#[repr(packed)]` struct-এর field-এর reference (`&s.field`) নেওয়া Unsafe/Forbidden হতে
//    পারে কারণ unaligned reference তৈরি করা Rust-এ **Undefined Behavior**!
