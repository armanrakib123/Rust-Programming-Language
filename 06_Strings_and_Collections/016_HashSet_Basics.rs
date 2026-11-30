//! # 016: `HashSet<T>` Basics & Set Theory Operations
//!
//! এই ফাইলে `std::collections::HashSet<T>` ব্যবহার করে Unique elements, Duplicate detection এবং
//! Mathematical Set Operations (`union`, `intersection`, `difference`, `symmetric_difference`) দেখানো হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - Graph Traversal (BFS/DFS visited set), Deduplication, Access Control List (ACL) ও
//!   Longest Consecutive Sequence (`O(n)`) সমস্যায় `HashSet` অপরিহার্য।
//!
//! ## Core Concepts:
//! - ভেতরে `HashSet<T>` আসলে `HashMap<T, ()>` (Zero-sized unit type value হিসেবে থাকে, তাই extra memory নেয় না!)।
//! - `insert(val)` -> `bool` ফেরত দেয় (`true` যদি নতুন হয়, `false` যদি আগে থেকেই থাকে)।

use std::collections::HashSet;

/// Array-তে কোনো duplicate আছে কিনা - O(n) Time, O(n) Space
pub fn contains_duplicate(nums: &[i32]) -> bool {
    let mut seen = HashSet::with_capacity(nums.len());
    for &n in nums {
        // !seen.insert(n) একসাথে check + insert করে এক hash lookup-এ!
        if !seen.insert(n) {
            return true;
        }
    }
    false
}

/// Longest Consecutive Sequence (Google/LeetCode Hard-style O(n) Solution)
pub fn longest_consecutive(nums: &[i32]) -> usize {
    let set: HashSet<i32> = nums.iter().copied().collect();
    let mut best = 0;

    for &n in &set {
        // শুধুমাত্র sequence-এর শুরু থেকে গণনা শুরু করব (যখন n-1 নেই)
        if !set.contains(&(n - 1)) {
            let mut curr = n;
            let mut streak = 1;
            while set.contains(&(curr + 1)) {
                curr += 1;
                streak += 1;
            }
            best = best.max(streak);
        }
    }
    best
}

fn main() {
    let mut backend_skills: HashSet<&str> = ["Rust", "Go", "Postgres", "Docker"].into_iter().collect();
    let systems_skills: HashSet<&str> = ["Rust", "C++", "Linux", "Docker"].into_iter().collect();

    // ১. Insert ও return value চেক
    println!("Inserted 'Kafka'? {}", backend_skills.insert("Kafka"));
    println!("Inserted 'Rust' again? {}", backend_skills.insert("Rust"));

    // ২. Set Operations
    let common: Vec<_> = backend_skills.intersection(&systems_skills).copied().collect();
    let all: Vec<_> = backend_skills.union(&systems_skills).copied().collect();
    let only_backend: Vec<_> = backend_skills.difference(&systems_skills).copied().collect();
    let sym_diff: Vec<_> = backend_skills.symmetric_difference(&systems_skills).copied().collect();

    println!("Intersection (Both): {:?}", common);
    println!("Union (All): {:?}", all);
    println!("Difference (Only Backend): {:?}", only_backend);
    println!("Symmetric Difference: {:?}", sym_diff);

    // ৩. Subset / Disjoint চেক
    let required: HashSet<&str> = ["Rust", "Docker"].into_iter().collect();
    println!("Has all required skills? {}", required.is_subset(&backend_skills));

    // ৪. Longest consecutive sequence
    let seq = [100, 4, 200, 1, 3, 2];
    println!("Longest consecutive length: {}", longest_consecutive(&seq));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_contains_duplicate() {
        assert!(contains_duplicate(&[1, 2, 3, 1]));
        assert!(!contains_duplicate(&[1, 2, 3, 4]));
        assert!(!contains_duplicate(&[]));
    }

    #[test]
    fn test_longest_consecutive() {
        assert_eq!(longest_consecutive(&[100, 4, 200, 1, 3, 2]), 4);
        assert_eq!(longest_consecutive(&[0, 3, 7, 2, 5, 8, 4, 6, 0, 1]), 9);
        assert_eq!(longest_consecutive(&[]), 0);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `if !set.insert(x)` প্যাটার্ন ব্যবহার করুন `if set.contains(&x) { ... } else { set.insert(x); }` এর বদলে—
//    এতে কোড ছোট হয় এবং hash lookup অর্ধেক কমে।
// 2. `intersection`, `union`, `difference` সবই lazy iterators দেয়; দরকার না হলে `.collect()` না করে
//    সরাসরি iterate করুন।
// 3. `HashSet<f64>` সরাসরি বানানো যায় না (`Eq`/`Hash` নেই); float রাখতে হলে wrapper বা bit-representation ব্যবহার করতে হয়।
