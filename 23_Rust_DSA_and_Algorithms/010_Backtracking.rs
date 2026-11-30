//! # 010: Backtracking (ব্যাকট্র্যাকিং — Subsets, Permutations, N-Queens)
//!
//! ## কেন এটি FAANG ও CP-এর জন্য গুরুত্বপূর্ণ:
//! - Combinatorial search (N-Queens, Word Search, Generate Parentheses, Combination Sum)
//!   FAANG coding round-এ প্রচুর আসে।
//!
//! ## Time & Space Complexity:
//! - Subsets: Time $O(n \cdot 2^n)$, Space $O(n)$ recursion stack
//! - Permutations: Time $O(n \cdot n!)$

/// 1. Subsets (Power Set) using Backtracking (`choose -> explore -> unchoose`)।
pub fn subsets(nums: &[i32]) -> Vec<Vec<i32>> {
    fn dfs(idx: usize, nums: &[i32], path: &mut Vec<i32>, res: &mut Vec<Vec<i32>>) {
        if idx == nums.len() {
            res.push(path.clone());
            return;
        }
        // Choice 1: skip nums[idx]
        dfs(idx + 1, nums, path, res);
        // Choice 2: include nums[idx]
        path.push(nums[idx]);
        dfs(idx + 1, nums, path, res);
        path.pop(); // Backtrack (unchoose)
    }

    let mut res = Vec::new();
    let mut path = Vec::new();
    dfs(0, nums, &mut path, &mut res);
    res
}

/// 2. Generate Valid Parentheses (`n` pairs)
pub fn generate_parentheses(n: usize) -> Vec<String> {
    fn backtrack(open: usize, close: usize, n: usize, cur: &mut String, out: &mut Vec<String>) {
        if cur.len() == 2 * n {
            out.push(cur.clone());
            return;
        }
        if open < n {
            cur.push('(');
            backtrack(open + 1, close, n, cur, out);
            cur.pop();
        }
        if close < open {
            cur.push(')');
            backtrack(open, close + 1, n, cur, out);
            cur.pop();
        }
    }

    let mut out = Vec::new();
    let mut cur = String::with_capacity(2 * n);
    backtrack(0, 0, n, &mut cur, &mut out);
    out
}

fn main() {
    println!("Subsets of [1, 2]: {:?}", subsets(&[1, 2]));
    println!("Valid parens (n=3): {:?}", generate_parentheses(3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backtracking() {
        assert_eq!(subsets(&[1, 2, 3]).len(), 8);
        assert_eq!(generate_parentheses(3).len(), 5); // Catalan(3) = 5
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Rust-এ `&mut Vec` / `&mut String` দিয়ে in-place `push`/`pop` করলে প্রতিটি recursive step-এ
//    নতুন heap allocation এড়ানো যায়, ফলে কোড C++-এর মতো দ্রুত হয়!
