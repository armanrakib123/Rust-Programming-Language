//! # 017: Constant Factor Optimization (কনস্ট্যান্ট ফ্যাক্টর টিউনিং)
//!
//! ## কেন এটি FAANG ও CP-এর জন্য গুরুত্বপূর্ণ:
//! - দুটি অ্যালগরিদমই $O(n)$ হতে পারে, কিন্তু একটির constant factor 10x ছোট হলে বাস্তবে
//!   সেটি ১০ গুণ দ্রুত চলবে (যেমন HashMap vs Direct Array, `%` vs `& (pow2 - 1)`)!

/// Fast Modulo when capacity is a Power of Two: `x % 64 == x & 63` (Division instruction এড়ানো!)
#[inline]
pub fn fast_ring_index(idx: usize, cap_pow2: usize) -> usize {
    debug_assert!(cap_pow2.is_power_of_two());
    idx & (cap_pow2 - 1)
}

/// Fast ASCII lowercase without branching or UTF-8 overhead (`u8::to_ascii_lowercase` বনাম manual)
pub fn fast_ascii_lower(bytes: &mut [u8]) {
    for b in bytes {
        b.make_ascii_lowercase();
    }
}

fn main() {
    println!("Ring index 130 mod 64: {}", fast_ring_index(130, 64));
    let mut text = *b"GOOGLE_RUST";
    fast_ascii_lower(&mut text);
    println!("Lowercased: {}", std::str::from_utf8(&text).unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constant_factors() {
        assert_eq!(fast_ring_index(130, 64), 130 % 64);
        let mut s = *b"FAANG";
        fast_ascii_lower(&mut s);
        assert_eq!(&s, b"faang");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Integer division (`%` বা `/`) CPU-তে 15–40 cycles নেয়, যেখানে bitwise `&` নেয় মাত্র 1 cycle!
//    তাই Ring Buffer, Hash Table buckets, ও Allocator slabs সবসময় Power-of-Two সাইজে রাখা হয়।
