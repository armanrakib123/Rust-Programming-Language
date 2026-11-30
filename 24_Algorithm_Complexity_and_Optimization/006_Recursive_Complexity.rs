//! # 006: Recursive Complexity & Memoization (টপ-ডাউন মেমোয়াইজেশন বনাম রিকার্সন)
//!
//! ## Core Concepts:
//! - Overlapping Subproblems-এ Memoization ছাড়া সময় Exponential ($O(2^n)$), কিন্তু Memoization
//!   যোগ করলেই **Number of Unique States $\times$ Transition Cost** (Polynomial)-এ নেমে আসে!

use std::collections::HashMap;

/// Memoized Word Break (Time $O(n^2)$, Space $O(n)$ instead of $O(2^n)$!)
pub fn word_break(s: &str, dict: &[&str]) -> bool {
    fn dfs<'a>(
        rem: &'a str,
        dict: &[&str],
        memo: &mut HashMap<&'a str, bool>,
    ) -> bool {
        if rem.is_empty() {
            return true;
        }
        if let Some(&cached) = memo.get(rem) {
            return cached;
        }
        for &word in dict {
            if let Some(rest) = rem.strip_prefix(word) {
                if dfs(rest, dict, memo) {
                    memo.insert(rem, true);
                    return true;
                }
            }
        }
        memo.insert(rem, false);
        false
    }

    let mut memo = HashMap::new();
    dfs(s, dict, &mut memo)
}

fn main() {
    println!("Word break 'applepenapple': {}", word_break("applepenapple", &["apple", "pen"]));
    println!("Word break 'catsandog': {}", word_break("catsandog", &["cats", "dog", "sand", "and", "cat"]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_memoized_word_break() {
        assert!(word_break("leetcode", &["leet", "code"]));
        assert!(!word_break("catsandog", &["cats", "dog", "sand", "and", "cat"]));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Rust-এ `&'a str` slice-কে memo key হিসেবে ব্যবহার করলে substring copy না করেই zero-alloc
//    HashMap lookup পাওয়া যায় (অথবা index `usize` key ব্যবহার করলে আরও দ্রুত `Vec<Option<bool>>`!)।
