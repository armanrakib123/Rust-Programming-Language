//! # 006: Prefix Sum & Difference Array (প্রিফিক্স সাম ও ডিফারেন্স অ্যারে)
//!
//! ## কেন এটি FAANG ও CP-এর জন্য গুরুত্বপূর্ণ:
//! - Range Sum Query `[l..=r]` এবং Range Update (`+val` on `[l..=r]`) $O(1)$ সময়ে করার জন্য
//!   Prefix Sum ও Difference Array অপরিহার্য।
//!
//! ## Time & Space Complexity:
//! - Build: $O(n)$, Range Query: $O(1)$, Range Update (Diff Array): $O(1)$

/// 1D Prefix Sum Engine (1-indexed padding যাতে `l == 0` edge case না লাগে)।
pub struct PrefixSum {
    pref: Vec<i64>,
}

impl PrefixSum {
    pub fn new(nums: &[i64]) -> Self {
        let mut pref = Vec::with_capacity(nums.len() + 1);
        pref.push(0);
        let mut acc = 0;
        for &x in nums {
            acc += x;
            pref.push(acc);
        }
        Self { pref }
    }

    /// Inclusive range `[l..=r]`-এর যোগফল O(1)-এ রিটার্ন করে।
    pub fn range_sum(&self, l: usize, r: usize) -> i64 {
        assert!(l <= r && r + 1 < self.pref.len());
        self.pref[r + 1] - self.pref[l]
    }
}

/// Difference Array: অসংখ্য range-add query O(1)-এ রেকর্ড করে শেষে O(n)-এ চূড়ান্ত অ্যারে বানায়।
pub fn apply_range_updates(n: usize, updates: &[(usize, usize, i64)]) -> Vec<i64> {
    let mut diff = vec![0i64; n + 1];
    for &(l, r, val) in updates {
        diff[l] += val;
        if r + 1 < diff.len() {
            diff[r + 1] -= val;
        }
    }
    let mut res = Vec::with_capacity(n);
    let mut running = 0;
    for i in 0..n {
        running += diff[i];
        res.push(running);
    }
    res
}

fn main() {
    let ps = PrefixSum::new(&[2, 4, 6, 8, 10]);
    println!("Sum [1..=3]: {}", ps.range_sum(1, 3));

    let updated = apply_range_updates(5, &[(1, 3, 10), (2, 4, 5)]);
    println!("After range updates: {:?}", updated);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prefix_and_diff_array() {
        let ps = PrefixSum::new(&[1, 2, 3, 4, 5]);
        assert_eq!(ps.range_sum(0, 4), 15);
        assert_eq!(ps.range_sum(1, 3), 9);
        assert_eq!(apply_range_updates(5, &[(0, 2, 3), (1, 4, 2)]), vec![3, 5, 5, 2, 2]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Overflow Prevention: CP/Interview-এ input `i32` হলেও prefix sum `i64` দিয়ে রাখুন।
// 2. Corporate Flight Bookings (LeetCode 1109) সরাসরি Difference Array-এর প্রবলেম।
