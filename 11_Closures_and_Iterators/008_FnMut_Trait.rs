//! # `FnMut` Trait (`FnMut(&mut self, Args) -> Output`)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Stateful callbacks যেমন event accumulators, custom sorting with counter, tree/graph
//!   traversal visitors, এবং `Iterator::for_each` / `Iterator::map`—এসব জায়গায় `FnMut`
//!   ব্যবহৃত হয়।
//! - যে ক্লোজার environment-এর কোনো ভেরিয়েবল mutate করে (কিন্তু consume/drop করে না),
//!   সেটি `FnMut` (এবং `FnOnce`) implement করে, কিন্তু `Fn` নয়!
//!
//! Core Concepts:
//! - `FnMut::call_mut(&mut self, args)` — mutable reference (`&mut self`) নেয়।
//! - তাই `FnMut` ক্লোজার কল করতে হলে parameter বা binding অবশ্যই `mut` হতে হবে।
//! - যদি আপনি `F: FnMut(...)` চান, তবে caller `Fn` এবং `FnMut` উভয় ধরনের ক্লোজারই দিতে পারবে।
//!
//! Time & Space Complexity:
//! - `O(1)` stateful update; কোনো extra synchronization overhead নেই (single-owner `&mut`).

/// একটি Tree/List Visitor ফাংশন যা `FnMut` ব্যবহার করে caller-কে state accumulate করতে দেয়।
pub fn traverse_and_visit<T, F>(items: &[T], mut visitor: F)
where
    F: FnMut(usize, &T),
{
    for (idx, item) in items.iter().enumerate() {
        visitor(idx, item);
    }
}

/// Real-world example: `sort_by` তে comparison count গুনতে `FnMut` ব্যবহৃত হয়!
pub fn sort_and_count_comparisons(nums: &mut [i32]) -> usize {
    let mut comparisons = 0usize;
    nums.sort_by(|a, b| {
        comparisons += 1;
        a.cmp(b)
    });
    comparisons
}

fn main() {
    let metrics = [120, 45, 300, 85, 210];
    let mut over_100_indices = Vec::new();
    let mut total = 0;

    // এই ক্লোজারটি দুটি বাইরের ভেরিয়েবলকে mutate করছে, তাই এটি `FnMut`!
    traverse_and_visit(&metrics, |idx, &val| {
        total += val;
        if val > 100 {
            over_100_indices.push(idx);
        }
    });

    println!("Total: {}, Over-100 indices: {:?}", total, over_100_indices);

    let mut data = [5, 1, 4, 2, 8];
    let cmp_count = sort_and_count_comparisons(&mut data);
    println!("Sorted: {:?} in {} comparisons", data, cmp_count);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fn_mut_accumulates_state() {
        let mut sum = 0;
        traverse_and_visit(&[10, 20, 30], |idx, &v| {
            sum += (idx as i32 + 1) * v;
        });
        // 1*10 + 2*20 + 3*30 = 140
        assert_eq!(sum, 140);
    }

    #[test]
    fn test_sort_counts_comparisons() {
        let mut arr = [3, 1, 2];
        let count = sort_and_count_comparisons(&mut arr);
        assert_eq!(arr, [1, 2, 3]);
        assert!(count >= 2);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Recursive `FnMut` Pitfall: আপনি একটি `FnMut` ক্লোজারকে তার নিজের ভেতর থেকে
//    সরাসরি call করতে পারবেন না (Rust-এ ক্লোজার recursive হতে পারে না, কারণ একটি `&mut`
//    borrow থাকাকালীন দ্বিতীয় `&mut` নেওয়া যায় না)। Recursion-এর জন্য `fn` ব্যবহার করুন।
// 2. `Iterator::map` কেন `FnMut` নেয়? যাতে `.map(|x| { count += 1; x * 2 })` এর মতো
//    stateful mapping করা যায়!
