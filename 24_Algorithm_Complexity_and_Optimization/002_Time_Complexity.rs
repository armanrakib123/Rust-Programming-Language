//! # 002: Time Complexity Analysis (টাইম কমপ্লেক্সিটি ও লুপ অ্যানালাইসিস)
//!
//! ## গুরুত্বপূর্ণ ধরন:
//! - **Nested dependent loop** (`for i in 0..n { for j in 0..i }`): $O(n^2 / 2) = O(n^2)$
//! - **Harmonic Series** (`for i in 1..=n { for j in (i..=n).step_by(i) }`): $O(n \log n)$ (Sieve/Divisors!)
//! - **Two Pointers / Sliding Window**: দেখতে nested `while` ভেতরে `for` মনে হলেও প্রতিটি pointer
//!   মোট $n$ বারের বেশি আগায় না -> $O(n)$!

/// Harmonic Series Example: `1..=n` পর্যন্ত প্রতিটি সংখ্যার মোট divisor সংখ্যা $O(n \log n)$-এ গণনা!
pub fn count_divisors_up_to(n: usize) -> Vec<usize> {
    let mut divs = vec![0usize; n + 1];
    for i in 1..=n {
        for multiple in (i..=n).step_by(i) {
            divs[multiple] += 1;
        }
    }
    divs
}

fn main() {
    let d = count_divisors_up_to(10);
    println!("Divisor counts 1..=10: {:?}", &d[1..]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_harmonic_divisor_count() {
        let d = count_divisors_up_to(6);
        assert_eq!(d[6], 4); // 1, 2, 3, 6
        assert_eq!(d[5], 2); // 1, 5
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Nested loop দেখলেই চোখ বন্ধ করে $O(n^2)$ বলবেন না! `step_by(i)`-এর মতো Harmonic loop
//    $O(n \log n)$ দেয়, আর Sieve of Eratosthenes দেয় $O(n \log \log n)$!
