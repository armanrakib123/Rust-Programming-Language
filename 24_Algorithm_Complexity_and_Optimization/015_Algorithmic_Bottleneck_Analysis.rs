//! # 015: Algorithmic Bottleneck Analysis ($O(n^2) \to O(n \log n) \to O(n)$ বিবর্তন)
//!
//! ## কেস স্টাডি: "Maximum Sum of Subarray of Size at Least K" বা "Range Frequency Query"
//! - প্রথমে ব্রুট-ফোর্স $O(n^2)$ সঠিক সমাধান দাঁড় করান, তারপর রিপিটেড কাজ (bottleneck)
//!   খুঁজে ডেটা স্ট্রাকচার বদলে $O(n)$-এ নামান!

/// Problem: একটি অ্যারে থেকে এমন দুটি index `i < j` বের করুন যাতে `prices[j] - prices[i]` সর্বোচ্চ হয়।
/// 1. Brute Force: O(n^2) Time, O(1) Space
pub fn max_profit_bruteforce(prices: &[i32]) -> i32 {
    let mut best = 0;
    for i in 0..prices.len() {
        for j in (i + 1)..prices.len() {
            best = best.max(prices[j] - prices[i]);
        }
    }
    best
}

/// 2. Bottleneck Removed: ডান পাশের `j`-এর জন্য বামের `min(prices[0..j])` জানলেই চলে! -> O(n) Time!
pub fn max_profit_optimal(prices: &[i32]) -> i32 {
    let mut min_so_far = i32::MAX;
    let mut best = 0;
    for &p in prices {
        min_so_far = min_so_far.min(p);
        best = best.max(p - min_so_far);
    }
    best
}

fn main() {
    let p = [7, 1, 5, 3, 6, 4];
    println!("Brute: {}, Optimal O(n): {}", max_profit_bruteforce(&p), max_profit_optimal(&p));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bottleneck_elimination() {
        let prices = [7, 1, 5, 3, 6, 4];
        assert_eq!(max_profit_bruteforce(&prices), max_profit_optimal(&prices));
        assert_eq!(max_profit_optimal(&[7, 6, 4, 3, 1]), 0);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Google ইন্টারভিউয়ে "Brute Force থেকে Bottleneck খুঁজে Optimal করা"-র প্রতিটি ধাপ জোরে বলে
//    ব্যাখ্যা করুন; এটিই আপনার Problem-Solving Signal দেখায়!
