//! # 018: Greedy Algorithms (গ্রিডি অ্যালগরিদম — Interval Scheduling, Jump Game)
//!
//! ## কেন এটি FAANG ও CP-এর জন্য গুরুত্বপূর্ণ:
//! - Greedy সমস্যার আসল চ্যালেঞ্জ কোড লেখা নয়, বরং **Greedy Choice Property** প্রমাণ করা
//!   (যেমন: Earliest-End-Time Sorting-এ Non-Overlapping Intervals)।
//!
//! ## Time & Space Complexity:
//! - Interval Scheduling: Time $O(n \log n)$, Space $O(1)$ extra
//! - Jump Game: Time $O(n)$, Space $O(1)$

/// 1. Merge Intervals — Start time দিয়ে sort করে overlap মেলানো।
pub fn merge_intervals(mut intervals: Vec<[i32; 2]>) -> Vec<[i32; 2]> {
    if intervals.is_empty() {
        return vec![];
    }
    intervals.sort_unstable_by_key(|iv| iv[0]);
    let mut merged = vec![intervals[0]];

    for iv in intervals.into_iter().skip(1) {
        let last = merged.last_mut().unwrap();
        if iv[0] <= last[1] {
            last[1] = last[1].max(iv[1]);
        } else {
            merged.push(iv);
        }
    }
    merged
}

/// 2. Jump Game II (Minimum jumps to reach end) — Greedy BFS-level range expansion
pub fn min_jumps(nums: &[usize]) -> usize {
    if nums.len() <= 1 {
        return 0;
    }
    let (mut jumps, mut cur_end, mut farthest) = (0, 0, 0);
    for i in 0..nums.len() - 1 {
        farthest = farthest.max(i + nums[i]);
        if i == cur_end {
            jumps += 1;
            cur_end = farthest;
        }
    }
    jumps
}

fn main() {
    let ivs = vec![[1, 3], [2, 6], [8, 10], [15, 18]];
    println!("Merged intervals: {:?}", merge_intervals(ivs));
    println!("Min jumps [2,3,1,1,4]: {}", min_jumps(&[2, 3, 1, 1, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_greedy() {
        assert_eq!(merge_intervals(vec![[1, 4], [4, 5]]), vec![[1, 5]]);
        assert_eq!(min_jumps(&[2, 3, 1, 1, 4]), 2);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Interval সমস্যায় সর্বদা জিজ্ঞেস করুন: "Start দিয়ে sort করবো না End দিয়ে?"
//    - Merge Intervals -> Start time sort
//    - Max Non-Overlapping Intervals / Meeting Rooms -> End time sort!
