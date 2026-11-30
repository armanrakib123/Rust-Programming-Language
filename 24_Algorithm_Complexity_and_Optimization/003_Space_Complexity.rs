//! # 003: Space Complexity (Auxiliary Space vs Total Space)
//!
//! ## Core Concepts:
//! - **Total Space** = Input size + Auxiliary (অতিরিক্ত) Space। ইন্টারভিউয়ে সাধারণত **Auxiliary Space** বোঝানো হয়।
//! - Recursion Stack-ও Space Complexity-তে গণনা হয় ($O(\text{depth})$)!
//! - Rust-এ in-place `&mut [T]` mutation করলে $O(1)$ auxiliary space অর্জন করা যায়।

/// 2D Grid DP-তে $O(R \times C)$ space-কে $O(C)$ space-এ নামিয়ে আনা (Unique Paths)
pub fn unique_paths_o_n_space(rows: usize, cols: usize) -> u64 {
    let mut dp = vec![1u64; cols];
    for _ in 1..rows {
        for c in 1..cols {
            dp[c] += dp[c - 1];
        }
    }
    dp[cols - 1]
}

/// In-place Array Reverse: O(1) Auxiliary Space!
pub fn reverse_in_place<T>(arr: &mut [T]) {
    let mut l = 0;
    let mut r = arr.len();
    while l + 1 < r {
        r -= 1;
        arr.swap(l, r);
        l += 1;
    }
}

fn main() {
    println!("Unique paths (3x7): {}", unique_paths_o_n_space(3, 7));
    let mut a = [1, 2, 3, 4, 5];
    reverse_in_place(&mut a);
    println!("Reversed in-place: {:?}", a);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_space_optimization() {
        assert_eq!(unique_paths_o_n_space(3, 7), 28);
        let mut arr = [10, 20, 30];
        reverse_in_place(&mut arr);
        assert_eq!(arr, [30, 20, 10]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Recursive DFS একটি skewed tree-তে $O(n)$ stack space নেয় (এবং stack overflow করতে পারে),
//    কিন্তু balanced tree-তে $O(\log n)$ নেয়।
