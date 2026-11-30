//! # 020: Advanced Algorithms (Segment Tree, Fenwick/BIT, Floyd-Warshall / Bellman-Ford)
//!
//! ## কেন এটি FAANG ও Competitive Programming-এর জন্য গুরুত্বপূর্ণ:
//! - Dynamic Range Sum + Point Update $O(\log n)$ সময়ে করার জন্য **Segment Tree** ও
//!   **Fenwick Tree (Binary Indexed Tree)** ICPC/Codeforces/Google KickStart-এ অপরিহার্য।
//!
//! ## Time & Space Complexity:
//! - Fenwick Tree (BIT): Build $O(n \log n)$, Update $O(\log n)$, Prefix Query $O(\log n)$, Space $O(n)$
//! - Segment Tree (Range Max): Build $O(n)$, Update/Query $O(\log n)$, Space $O(2n)$ iterative

/// 1. Iterative Segment Tree for Range Maximum Query + Point Update (2*n space!)
pub struct SegTreeMax {
    n: usize,
    tree: Vec<i64>,
}

impl SegTreeMax {
    pub fn new(arr: &[i64]) -> Self {
        let n = arr.len();
        let mut tree = vec![i64::MIN; 2 * n];
        tree[n..2 * n].copy_from_slice(arr);
        for i in (1..n).rev() {
            tree[i] = tree[2 * i].max(tree[2 * i + 1]);
        }
        Self { n, tree }
    }

    pub fn update(&mut self, mut idx: usize, val: i64) {
        idx += self.n;
        self.tree[idx] = val;
        while idx > 1 {
            idx /= 2;
            self.tree[idx] = self.tree[2 * idx].max(self.tree[2 * idx + 1]);
        }
    }

    /// Half-open range `[l..r)`-এর maximum O(log n)-এ বের করে।
    pub fn query_max(&self, mut l: usize, mut r: usize) -> i64 {
        let mut res = i64::MIN;
        l += self.n;
        r += self.n;
        while l < r {
            if l & 1 == 1 {
                res = res.max(self.tree[l]);
                l += 1;
            }
            if r & 1 == 1 {
                r -= 1;
                res = res.max(self.tree[r]);
            }
            l /= 2;
            r /= 2;
        }
        res
    }
}

/// 2. Fenwick Tree (Binary Indexed Tree) — 1-indexed
pub struct FenwickTree {
    bit: Vec<i64>,
}

impl FenwickTree {
    pub fn new(n: usize) -> Self {
        Self { bit: vec![0; n + 1] }
    }

    /// 0-indexed `idx`-তে `delta` যোগ করে।
    pub fn add(&mut self, idx: usize, delta: i64) {
        let mut i = idx + 1;
        while i < self.bit.len() {
            self.bit[i] += delta;
            i += i & i.wrapping_neg(); // Lowest set bit যোগ
        }
    }

    /// Prefix sum `[0..=idx]`
    pub fn prefix_sum(&self, idx: usize) -> i64 {
        let mut i = idx + 1;
        let mut sum = 0;
        while i > 0 {
            sum += self.bit[i];
            i -= i & i.wrapping_neg();
        }
        sum
    }
}

fn main() {
    let mut seg = SegTreeMax::new(&[1, 5, 2, 8, 3]);
    println!("Max [1..4): {}", seg.query_max(1, 4));
    seg.update(2, 12);
    println!("Max [1..4) after update: {}", seg.query_max(1, 4));

    let mut bit = FenwickTree::new(5);
    for (i, v) in [10, 20, 30, 40, 50].into_iter().enumerate() {
        bit.add(i, v);
    }
    println!("BIT prefix sum [0..=3]: {}", bit.prefix_sum(3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_segtree_and_fenwick() {
        let mut seg = SegTreeMax::new(&[2, 7, 1, 9, 4]);
        assert_eq!(seg.query_max(0, 3), 7);
        seg.update(2, 15);
        assert_eq!(seg.query_max(0, 3), 15);

        let mut bit = FenwickTree::new(4);
        bit.add(0, 5);
        bit.add(2, 10);
        assert_eq!(bit.prefix_sum(2), 15);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Unsigned `usize`-এ Fenwick LSB trick (`i & (!i + 1)` বা `i & i.wrapping_neg()`) খুব পরিষ্কার;
//    অবশ্যই 1-indexed রাখবেন যাতে `i > 0` লুপ ঠিকমতো থামে!
