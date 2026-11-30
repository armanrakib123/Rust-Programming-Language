//! # 008: Sorting Algorithms (Merge Sort, Quick Sort, Counting/Bucket Patterns)
//!
//! ## কেন এটি FAANG ও CP-এর জন্য গুরুত্বপূর্ণ:
//! - "Count Inversions", "Kth Largest Element (Quickselect)", "Sort Colors", এবং Custom Comparator
//!   সার্টিং ইন্টারভিউয়ে নিয়মিত আসে।
//!
//! ## Time & Space Complexity:
//! - Merge Sort: Always $O(n \log n)$ Time, $O(n)$ Space, Stable
//! - Quickselect (avg): $O(n)$ Time, $O(1)$ Space

/// Merge Sort + Inversion Count: অ্যারে সাজানোর সাথে কতটি pair `(i < j, a[i] > a[j])` আছে তা গোনে।
pub fn merge_sort_count_inversions(arr: &mut [i32]) -> usize {
    let n = arr.len();
    if n <= 1 {
        return 0;
    }
    let mid = n / 2;
    let mut inv = merge_sort_count_inversions(&mut arr[..mid]);
    inv += merge_sort_count_inversions(&mut arr[mid..]);

    let mut merged = Vec::with_capacity(n);
    let (left, right) = arr.split_at(mid);
    let (mut i, mut j) = (0, 0);

    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            merged.push(left[i]);
            i += 1;
        } else {
            merged.push(right[j]);
            inv += left.len() - i; // ডান পাশের উপাদান বাম পাশের বাকি সবগুলোর চেয়ে ছোট!
            j += 1;
        }
    }
    merged.extend_from_slice(&left[i..]);
    merged.extend_from_slice(&right[j..]);
    arr.copy_from_slice(&merged);
    inv
}

/// Dutch National Flag (3-way partition): 0, 1, 2 কে O(n) Time এবং O(1) Space-এ সাজায়।
pub fn sort_colors(nums: &mut [u8]) {
    let (mut low, mut mid, mut high) = (0usize, 0usize, nums.len());
    while mid < high {
        match nums[mid] {
            0 => {
                nums.swap(low, mid);
                low += 1;
                mid += 1;
            }
            1 => mid += 1,
            _ => {
                high -= 1;
                nums.swap(mid, high);
            }
        }
    }
}

fn main() {
    let mut a = [2, 4, 1, 3, 5];
    let inv = merge_sort_count_inversions(&mut a);
    println!("Sorted: {:?}, Inversions: {}", a, inv);

    let mut colors = [2, 0, 2, 1, 1, 0];
    sort_colors(&mut colors);
    println!("Sorted colors: {:?}", colors);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge_sort_and_dutch_flag() {
        let mut arr = [8, 4, 2, 1];
        assert_eq!(merge_sort_count_inversions(&mut arr), 6);
        assert_eq!(arr, [1, 2, 4, 8]);

        let mut c = [2, 0, 1];
        sort_colors(&mut c);
        assert_eq!(c, [0, 1, 2]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Rust-এ `vec.sort()` হলো DriftSort (TimSort-এর আধুনিক রূপ, stable, $O(n)$ extra mem),
//    আর `vec.sort_unstable()` হলো Pattern-Defeating Quicksort (pdqsort, $O(1)$ mem, দ্রুততর)।
