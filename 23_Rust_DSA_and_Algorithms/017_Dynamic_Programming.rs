//! # 017: Dynamic Programming (ডাইনামিক প্রোগ্রামিং — 1D, 2D Knapsack, LCS)
//!
//! ## কেন এটি FAANG ও CP-এর জন্য গুরুত্বপূর্ণ:
//! - DP হলো CP ও Google/Meta Hard ইন্টারভিউয়ের চূড়ান্ত পরীক্ষা।
//! - Top-Down (Memoization) থেকে Bottom-Up (Tabulation) ও Space Optimization $O(n)$ শেখা জরুরি।
//!
//! ## Time & Space Complexity:
//! - Coin Change: Time $O(\text{amount} \times \text{coins})$, Space $O(\text{amount})$
//! - LCS (Space-optimized): Time $O(n \cdot m)$, Space $O(\min(n, m))$

/// 1. Coin Change (Minimum Coins) — 1D Bottom-Up DP
pub fn min_coins(coins: &[usize], amount: usize) -> Option<usize> {
    let inf = amount + 1;
    let mut dp = vec![inf; amount + 1];
    dp[0] = 0;

    for a in 1..=amount {
        for &c in coins {
            if c <= a && dp[a - c] + 1 < dp[a] {
                dp[a] = dp[a - c] + 1;
            }
        }
    }
    if dp[amount] > amount { None } else { Some(dp[amount]) }
}

/// 2. 0/1 Knapsack (Space-optimized 1D DP — ডান থেকে বামে iterate করতে হয়!)
pub fn knapsack_01(weights: &[usize], values: &[u64], capacity: usize) -> u64 {
    let mut dp = vec![0u64; capacity + 1];
    for (&w, &v) in weights.iter().zip(values.iter()) {
        // 0/1 Knapsack-এ প্রতিটি item একবারই নেওয়া যায়, তাই reverse loop!
        for cap in (w..=capacity).rev() {
            dp[cap] = dp[cap].max(dp[cap - w] + v);
        }
    }
    dp[capacity]
}

/// 3. Longest Common Subsequence (LCS)
pub fn lcs_len(a: &str, b: &str) -> usize {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut prev = vec![0usize; b.len() + 1];
    let mut curr = vec![0usize; b.len() + 1];

    for &ca in a {
        for (j, &cb) in b.iter().enumerate() {
            curr[j + 1] = if ca == cb {
                prev[j] + 1
            } else {
                prev[j + 1].max(curr[j])
            };
        }
        std::mem::swap(&mut prev, &mut curr);
        curr.fill(0);
    }
    prev[b.len()]
}

fn main() {
    println!("Min coins for 11 using [1,2,5]: {:?}", min_coins(&[1, 2, 5], 11));
    println!("0/1 Knapsack max value: {}", knapsack_01(&[1, 3, 4], &[15, 20, 30], 4));
    println!("LCS('abcde', 'ace'): {}", lcs_len("abcde", "ace"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dp_problems() {
        assert_eq!(min_coins(&[1, 2, 5], 11), Some(3));
        assert_eq!(min_coins(&[2], 3), None);
        assert_eq!(knapsack_01(&[1, 3, 4], &[15, 20, 30], 4), 35);
        assert_eq!(lcs_len("abcde", "ace"), 3);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Unbounded Knapsack-এ loop চলে বাম থেকে ডানে (`w..=capacity`), আর 0/1 Knapsack-এ ডান থেকে বামে!
// 2. `std::mem::swap(&mut prev, &mut curr)` দিয়ে O(1) pointer swap করলে allocation হয় না।
