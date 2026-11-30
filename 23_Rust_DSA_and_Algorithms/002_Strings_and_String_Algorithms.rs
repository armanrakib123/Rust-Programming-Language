//! # 002: Strings and String Algorithms (স্ট্রিং ও KMP/Palindrome/Anagram)
//!
//! ## কেন এটি FAANG ও CP-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এ `String` UTF-8 হওয়ায় indexing `s[i]` সরাসরি করা যায় না; ASCII/CP সমস্যায়
//!   `s.as_bytes()` (`&[u8]`) ব্যবহার করলে $O(1)$ indexing ও সর্বোচ্চ স্পিড পাওয়া যায়!
//!
//! ## Time & Space Complexity:
//! - KMP Pattern Search: Time $O(n + m)$, Space $O(m)$
//! - Frequency Anagram Check: Time $O(n)$, Space $O(1)$ (26-size array)

/// KMP (Knuth-Morris-Pratt) LPS (Longest Prefix Suffix) table তৈরি ও সাবস্ট্রিং সার্চ।
pub fn kmp_search(text: &str, pattern: &str) -> Option<usize> {
    let t = text.as_bytes();
    let p = pattern.as_bytes();
    if p.is_empty() {
        return Some(0);
    }
    if p.len() > t.len() {
        return None;
    }

    // LPS array নির্মাণ: O(m)
    let mut lps = vec![0usize; p.len()];
    let mut len = 0;
    let mut i = 1;
    while i < p.len() {
        if p[i] == p[len] {
            len += 1;
            lps[i] = len;
            i += 1;
        } else if len != 0 {
            len = lps[len - 1];
        } else {
            lps[i] = 0;
            i += 1;
        }
    }

    // Text-এর ওপর matching: O(n)
    let (mut ti, mut pi) = (0, 0);
    while ti < t.len() {
        if t[ti] == p[pi] {
            ti += 1;
            pi += 1;
            if pi == p.len() {
                return Some(ti - pi);
            }
        } else if pi != 0 {
            pi = lps[pi - 1];
        } else {
            ti += 1;
        }
    }
    None
}

/// Lowercase ASCII Anagram চেক — HashMap ছাড়াই fixed `[i32; 26]` দিয়ে O(1) space!
pub fn is_anagram_ascii(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut freq = [0i32; 26];
    for &ch in a.as_bytes() {
        freq[(ch - b'a') as usize] += 1;
    }
    for &ch in b.as_bytes() {
        let idx = (ch - b'a') as usize;
        freq[idx] -= 1;
        if freq[idx] < 0 {
            return false;
        }
    }
    true
}

fn main() {
    println!("KMP match index: {:?}", kmp_search("abxabcabcaby", "abcaby"));
    println!("Is anagram ('listen', 'silent'): {}", is_anagram_ascii("listen", "silent"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kmp() {
        assert_eq!(kmp_search("abxabcabcaby", "abcaby"), Some(6));
        assert_eq!(kmp_search("hello", "world"), None);
    }

    #[test]
    fn test_anagram() {
        assert!(is_anagram_ascii("anagram", "nagaram"));
        assert!(!is_anagram_ascii("rat", "car"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. CP ও LeetCode-এ ASCII স্ট্রিং হলে `s.as_bytes()` ব্যবহার করলে `.chars().nth(i)`-এর $O(n)$
//    ট্র্যাপ এড়ানো যায় এবং bounds-checked `u8` slice-এ দারুণ cache performance মেলে।
