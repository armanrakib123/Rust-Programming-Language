//! # 018: Tradeoffs in Algorithm Design (Time-Space Tradeoff & Exact vs Approximate)
//!
//! ## Core System Design & Algorithmic Tradeoffs:
//! 1. **Time vs Space**: Precomputed HashMap / Lookup Table / Memoization দিয়ে $O(n)$ সময়
//!    বাঁচানো যায় $O(n)$ মেমোরির বিনিময়ে।
//! 2. **Exact vs Probabilistic (Approximate)**: কোটি কোটি user ID-এর unique count বা membership
//!    চেক করতে $O(n)$ HashSet-এর বদলে **Bloom Filter** (membership, false positives allowed) বা
//!    **HyperLogLog** (cardinality) ব্যবহার করলে মাত্র কয়েক KB RAM-এ কাজ হয়!

/// সরল Bloom Filter (Fixed bitset + Double Hashing — Space-for-Exactness Tradeoff!)
pub struct SimpleBloomFilter {
    bits: Vec<bool>,
}

impl SimpleBloomFilter {
    pub fn new(m_bits: usize) -> Self {
        Self { bits: vec![false; m_bits] }
    }

    fn hashes(&self, item: &str) -> (usize, usize) {
        let (mut h1, mut h2) = (5381usize, 0usize);
        for &b in item.as_bytes() {
            h1 = h1.wrapping_mul(33).wrapping_add(b as usize);
            h2 = h2.wrapping_mul(131).wrapping_add(b as usize);
        }
        (h1 % self.bits.len(), h2 % self.bits.len())
    }

    pub fn insert(&mut self, item: &str) {
        let (a, b) = self.hashes(item);
        self.bits[a] = true;
        self.bits[b] = true;
    }

    /// `false` মানে ১০০% নেই; `true` মানে "সম্ভবত আছে" (No False Negatives!)
    pub fn might_contain(&self, item: &str) -> bool {
        let (a, b) = self.hashes(item);
        self.bits[a] && self.bits[b]
    }
}

fn main() {
    let mut bf = SimpleBloomFilter::new(128);
    bf.insert("malicious.example.com");
    println!("Contains malicious? {}", bf.might_contain("malicious.example.com"));
    println!("Contains google.com? {}", bf.might_contain("google.com"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bloom_no_false_negatives() {
        let mut bf = SimpleBloomFilter::new(256);
        bf.insert("rust_key");
        assert!(bf.might_contain("rust_key"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. RocksDB, LevelDB, Cassandra, Chrome Safe Browsing — সবগুলোতে অপ্রয়োজনীয় Disk I/O এড়াতে
//    Bloom Filter ব্যবহার করা হয়!
