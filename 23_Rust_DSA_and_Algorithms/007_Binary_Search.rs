//! # 007: Binary Search & Binary Search on Answer (বাইনারি সার্চ)
//!
//! ## কেন এটি FAANG ও CP-এর জন্য গুরুত্বপূর্ণ:
//! - Google ইন্টারভিউয়ের অন্যতম প্রিয় প্যাটার্ন হলো **Binary Search on Answer**
//!   (যেমন: Koko Eating Bananas, Capacity To Ship Packages Within D Days, Split Array Largest Sum)।
//!
//! ## Time & Space Complexity:
//! - Time: $O(n \log(\text{range}))$ বা সাধারণ সার্চে $O(\log n)$, Space: $O(1)$

/// Lower Bound: sorted slice-এ প্রথম `index` যেখানে `arr[index] >= target`।
pub fn lower_bound(arr: &[i32], target: i32) -> usize {
    let (mut lo, mut hi) = (0, arr.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2; // Overflow-safe midpoint!
        if arr[mid] < target {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

/// Binary Search on Answer: `days` দিনের মধ্যে সব package পাঠাতে সর্বনিম্ন ship capacity কত?
pub fn min_ship_capacity(weights: &[i32], days: i32) -> i32 {
    let mut lo = *weights.iter().max().unwrap_or(&0);
    let mut hi: i32 = weights.iter().sum();

    let can_ship = |cap: i32| -> bool {
        let mut needed_days = 1;
        let mut cur_load = 0;
        for &w in weights {
            if cur_load + w > cap {
                needed_days += 1;
                cur_load = w;
            } else {
                cur_load += w;
            }
        }
        needed_days <= days
    };

    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if can_ship(mid) {
            hi = mid; // আরও ছোট capacity সম্ভব কিনা দেখি
        } else {
            lo = mid + 1;
        }
    }
    lo
}

fn main() {
    let nums = [1, 3, 3, 5, 8];
    println!("Lower bound of 3: {}", lower_bound(&nums, 3));
    println!("Min ship capacity (5 days): {}", min_ship_capacity(&[1,2,3,4,5,6,7,8,9,10], 5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_binary_search_variants() {
        assert_eq!(lower_bound(&[1, 3, 3, 5, 8], 3), 1);
        assert_eq!(lower_bound(&[1, 3, 3, 5, 8], 4), 3);
        assert_eq!(min_ship_capacity(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10], 5), 15);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `(lo + hi) / 2` বড় index-এ overflow করে; সর্বদা `lo + (hi - lo) / 2` ব্যবহার করুন।
// 2. Rust std-এ `slice::partition_point(|&x| x < target)` হলো built-in `lower_bound`!
