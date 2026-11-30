//! # 012: Memory Layout of Structs (স্ট্রাক্টের মেমোরি লেআউট ও Field Reordering)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Rust compiler (`#[repr(Rust)]`) পারফরম্যান্স ও RAM বাঁচাতে struct-এর fields অটো reorder করে!
//! - High-throughput সিস্টেমে millions of structs থাকলে layout বোঝা মানেই 30–50% RAM সাশ্রয়।

use std::mem::{align_of, size_of};

/// Default Rust layout: compiler স্বয়ংক্রিয়ভাবে fields reorder করে padding কমায়।
struct RustAutoLayout {
    a: u8,
    b: u64,
    c: u8,
}

/// C-compatible layout: field order হুবহু রাখা হয় (C ABI / FFI-তে অপরিহার্য)।
#[repr(C)]
struct CLayoutUnoptimized {
    a: u8,  // 1 byte + 7 bytes padding
    b: u64, // 8 bytes
    c: u8,  // 1 byte + 7 bytes trailing padding = 24 bytes!
}

#[repr(C)]
struct CLayoutOptimized {
    b: u64, // 8 bytes
    a: u8,  // 1 byte
    c: u8,  // 1 byte + 6 bytes trailing padding = 16 bytes!
}

fn main() {
    println!("RustAutoLayout: size={}, align={}", size_of::<RustAutoLayout>(), align_of::<RustAutoLayout>());
    println!("CLayoutUnoptimized: size={}, align={}", size_of::<CLayoutUnoptimized>(), align_of::<CLayoutUnoptimized>());
    println!("CLayoutOptimized: size={}, align={}", size_of::<CLayoutOptimized>(), align_of::<CLayoutOptimized>());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_struct_layout_sizes() {
        assert_eq!(size_of::<RustAutoLayout>(), 16);
        assert_eq!(size_of::<CLayoutUnoptimized>(), 24);
        assert_eq!(size_of::<CLayoutOptimized>(), 16);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Enum Niche Optimization: `Option<NonNull<T>>`, `Option<&T>`, `Option<Box<T>>`-এর সাইজ
//    কোনো extra tag byte ছাড়াই মাত্র 8 bytes (null pointer = None)!
