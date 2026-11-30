//! # 005: Recurrence Relations & Master Theorem (রিকারেন্স রিলেশন)
//!
//! ## Master Theorem সংক্ষেপ ($T(n) = aT(n/b) + f(n)$):
//! - **Binary Search**: $T(n) = T(n/2) + O(1) \implies O(\log n)$
//! - **Merge Sort**: $T(n) = 2T(n/2) + O(n) \implies O(n \log n)$
//! - **Karatsuba / Strassen**: $T(n) = 3T(n/2) + O(n) \implies O(n^{\log_2 3}) \approx O(n^{1.585})$
//! - **Naive Fibonacci**: $T(n) = T(n-1) + T(n-2) + O(1) \implies O(\phi^n) \approx O(1.618^n)$

/// $T(n) = 2T(n/2) + O(1)$: Binary Tree-এর সব নোডের যোগফল = $O(n)$ (Master Theorem Case 1!)
pub fn recursive_sum(slice: &[i64]) -> i64 {
    match slice.len() {
        0 => 0,
        1 => slice[0],
        n => {
            let mid = n / 2;
            recursive_sum(&slice[..mid]) + recursive_sum(&slice[mid..])
        }
    }
}

fn main() {
    println!("Divide-and-Conquer sum: {}", recursive_sum(&[1, 2, 3, 4, 5, 6]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_recursive_sum() {
        assert_eq!(recursive_sum(&[10, 20, 30, 40]), 100);
        assert_eq!(recursive_sum(&[]), 0);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. $T(n) = 2T(n/2) + O(1)$-এ কাজ $O(1)$ হলেও leaf সংখ্যা $n$ হওয়ায় মোট সময় $O(n)$ (কখনো $O(\log n)$ নয়!)।
