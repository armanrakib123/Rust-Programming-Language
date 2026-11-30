//! # 009: Recursion & Divide-and-Conquer (রিকার্সন ও ডিভাইড-এন্ড-কনকার)
//!
//! ## কেন এটি FAANG ও CP-এর জন্য গুরুত্বপূর্ণ:
//! - Tree/Graph traversal, Fast Exponentiation ($a^b \bmod m$), এবং Divide-and-Conquer অ্যালগরিদম
//!   Recursion ছাড়া চিন্তা করা কঠিন।
//!
//! ## Time & Space Complexity:
//! - Binary Exponentiation: Time $O(\log e)$, Space $O(1)$ iterative / $O(\log e)$ recursive

/// Modular Fast Exponentiation ($base^{exp} \bmod m$) — CP-র অন্যতম অপরিহার্য ফাংশন।
pub fn mod_pow(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
    if modulus == 1 {
        return 0;
    }
    let mut result = 1u64;
    base %= modulus;
    while exp > 0 {
        if exp & 1 == 1 {
            result = ((result as u128 * base as u128) % modulus as u128) as u64;
        }
        base = ((base as u128 * base as u128) % modulus as u128) as u64;
        exp >>= 1;
    }
    result
}

/// Recursive Binary Exponentiation (Divide & Conquer চিন্তাধারা দেখানোর জন্য)।
pub fn fast_pow(x: f64, n: i64) -> f64 {
    fn helper(x: f64, n: u64) -> f64 {
        if n == 0 {
            return 1.0;
        }
        let half = helper(x, n / 2);
        if n % 2 == 0 {
            half * half
        } else {
            half * half * x
        }
    }
    if n < 0 {
        1.0 / helper(x, n.unsigned_abs())
    } else {
        helper(x, n as u64)
    }
}

fn main() {
    println!("2^10 mod 1000 = {}", mod_pow(2, 10, 1000));
    println!("2.0^-2 = {}", fast_pow(2.0, -2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pow() {
        assert_eq!(mod_pow(2, 10, 1_000_000_007), 1024);
        assert!((fast_pow(2.0, -2) - 0.25).abs() < 1e-9);
        assert!((fast_pow(2.0, 10) - 1024.0).abs() < 1e-9);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Stack Overflow সাবধানতা: Rust-এ Tail-Call Optimization (TCO) guaranteed নয়! তাই $10^5$ depth
//    থাকলে recursion-এর বদলে explicit `Vec` stack দিয়ে iterative লিখুন।
// 2. `i32::MIN.abs()` panic করে overflow-এ! তাই `n.unsigned_abs()` ব্যবহার করাই নিরাপদ।
