//! # 009: Cache Locality (ক্যাশ লোকালিটি — Row-Major vs Column-Major & Vec vs LinkedList)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - L1 Cache hit লাগে ~1 nanosecond, কিন্তু Main RAM access লাগে ~100 nanoseconds (১০০ গুণ ধীর!)।
//! - CPU যখন `arr[0]` পড়ে, সে পুরো 64-byte cache line (`arr[0..16]`) একসাথে নিয়ে আসে।
//!   তাই contiguous `Vec<T>` pointer-chasing `LinkedList<T>`-এর চেয়ে ১০–৫০ গুণ দ্রুত!

/// Row-major traversal (Cache-friendly: মেমোরিতে পাশাপাশি থাকা বাইট পরপর পড়া হয়)
pub fn sum_row_major(matrix: &[Vec<i64>]) -> i64 {
    let mut sum = 0;
    for row in matrix {
        for &val in row {
            sum += val;
        }
    }
    sum
}

/// Flat 1D Matrix (আরও ভালো Cache Locality: প্রতিটি row-এর জন্য আলাদা heap allocation নেই!)
pub struct FlatMatrix {
    cols: usize,
    data: Vec<i64>,
}

impl FlatMatrix {
    pub fn new(rows: usize, cols: usize, fill: i64) -> Self {
        Self { cols, data: vec![fill; rows * cols] }
    }
    #[inline]
    pub fn get(&self, r: usize, c: usize) -> i64 {
        self.data[r * self.cols + c]
    }
    pub fn sum_all(&self) -> i64 {
        self.data.iter().sum()
    }
}

fn main() {
    let m = FlatMatrix::new(100, 100, 1);
    println!("FlatMatrix sum: {}, sample(5,5): {}", m.sum_all(), m.get(5, 5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_flat_matrix() {
        let m = FlatMatrix::new(4, 5, 2);
        assert_eq!(m.sum_all(), 40);
        assert_eq!(sum_row_major(&[vec![1, 2], vec![3, 4]]), 10);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. কখনোই 2D grid বা DP টেবিলে পারফরম্যান্স চাইলে `Vec<Vec<T>>` ব্যবহার করবেন না;
//    একটি single `Vec<T>` (`vec![0; rows * cols]`) ব্যবহার করুন!
