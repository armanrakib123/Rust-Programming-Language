//! # 016: Memory Bandwidth Optimization (মেমোরি ব্যান্ডউইথ ও Bitset / Compact Encoding)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - অনেক অ্যালগরিদম CPU-bound নয়, বরং **Memory-Bandwidth-Bound** (CPU অপেক্ষা করে RAM থেকে
//!   ডেটা আসার জন্য)!
//! - `Vec<bool>` প্রতি boolean-এ 1 byte (8 bits) নেয়; **Bitset (`Vec<u64>`)** ব্যবহার করলে
//!   ৮ গুণ কম RAM ও ৮ গুণ বেশি cache bandwidth পাওয়া যায় (Sieve of Eratosthenes, Bloom Filter)!

/// Compact Bitset (প্রতি 64টি boolean মাত্র একটি `u64`-এ!)
pub struct BitSet {
    words: Vec<u64>,
}

impl BitSet {
    pub fn new(num_bits: usize) -> Self {
        let word_count = (num_bits + 63) / 64;
        Self { words: vec![0; word_count] }
    }

    #[inline]
    pub fn set(&mut self, idx: usize) {
        self.words[idx >> 6] |= 1u64 << (idx & 63);
    }

    #[inline]
    pub fn get(&self, idx: usize) -> bool {
        (self.words[idx >> 6] & (1u64 << (idx & 63))) != 0
    }

    /// CPU POPCNT instruction দিয়ে O(N/64) সময়ে মোট set bit গণনা!
    pub fn count_ones(&self) -> u32 {
        self.words.iter().map(|w| w.count_ones()).sum()
    }
}

fn main() {
    let mut bs = BitSet::new(1000);
    bs.set(5);
    bs.set(500);
    bs.set(999);
    println!("Bit 500 set? {}, Total ones: {}", bs.get(500), bs.count_ones());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compact_bitset() {
        let mut bs = BitSet::new(128);
        bs.set(0);
        bs.set(64);
        bs.set(127);
        assert!(bs.get(64));
        assert!(!bs.get(65));
        assert_eq!(bs.count_ones(), 3);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `u64::count_ones()` আধুনিক x86/ARM CPU-তে সরাসরি single hardware `POPCNT` instruction-এ
//    রূপান্তরিত হয় — bitset intersection/union count করার সবচেয়ে দ্রুততম উপায়!
