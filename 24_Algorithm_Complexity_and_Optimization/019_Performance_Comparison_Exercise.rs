//! # 019: Performance Comparison Exercise (Vec Scan vs HashMap vs Binary Search)
//!
//! ## প্র্যাকটিক্যাল অনুশীলন:
//! - একই সমস্যার (Top-K / Frequency Count / Intersection) একাধিক ইমপ্লিমেন্টেশন লিখে
//!   Complexity এবং বাস্তব runtime তুলনা করা।

use std::collections::{HashMap, HashSet};
use std::time::Instant;

pub fn intersection_sorted_two_pointers(a: &[i32], b: &[i32]) -> Vec<i32> {
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::new();
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            if out.last() != Some(&a[i]) {
                out.push(a[i]);
            }
            i += 1;
            j += 1;
        } else if a[i] < b[j] {
            i += 1;
        } else {
            j += 1;
        }
    }
    out
}

pub fn intersection_hashset(a: &[i32], b: &[i32]) -> Vec<i32> {
    let set_a: HashSet<i32> = a.iter().copied().collect();
    let mut seen = HashSet::new();
    b.iter()
        .copied()
        .filter(|x| set_a.contains(x) && seen.insert(*x))
        .collect()
}

fn main() {
    let a: Vec<i32> = (0..10_000).collect();
    let b: Vec<i32> = (5_000..15_000).collect();

    let t1 = Instant::now();
    let r1 = intersection_sorted_two_pointers(&a, &b);
    let d1 = t1.elapsed();

    let t2 = Instant::now();
    let r2 = intersection_hashset(&a, &b);
    let d2 = t2.elapsed();

    let _map_dummy: HashMap<i32, i32> = HashMap::new();
    println!("Sorted Two-Pointer: {} items in {:?} | HashSet: {} items in {:?}", r1.len(), d1, r2.len(), d2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_intersections() {
        let a = [1, 2, 2, 3, 4];
        let b = [2, 2, 4, 6];
        assert_eq!(intersection_sorted_two_pointers(&a, &b), vec![2, 4]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. দুইটি sorted array-র একটি খুব ছোট ($m = 10$) আর অন্যটি বিশাল ($n = 10^7$) হলে
//    $O(m + n)$-এর চেয়ে ছোটটির প্রতিটি উপাদানের জন্য বড়টিতে **Binary Search ($O(m \log n)$)** অনেক দ্রুত!
