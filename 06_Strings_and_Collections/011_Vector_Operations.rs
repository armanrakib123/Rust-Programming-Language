//! # 011: Vector Operations (`push`, `pop`, `remove`, `swap_remove`, `retain`, `drain`)
//!
//! এই ফাইলে `Vec<T>`-এর mutation operations এবং তাদের Time Complexity তুলনা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - `remove(idx)` হলো `O(n)`, কিন্তু যদি order গুরুত্বপূর্ণ না হয় তবে `swap_remove(idx)` হলো **`O(1)`**!
//! - In-place filtering-এর জন্য `retain` ব্যবহার করলে নতুন `Vec` allocate না করেই `O(n)`-এ কাজ হয়।
//!
//! ## Core Concepts:
//! - `push` / `pop`: Amortized `O(1)`।
//! - `insert(i, x)` / `remove(i)`: `O(n)` (elements shift করতে হয়)।
//! - `swap_remove(i)`: `O(1)` (শেষ element-কে `i`-তে এনে pop করে, order বদলায়)।
//! - `retain(|x| ...)`: In-place filter, order ঠিক রাখে, `O(n)`।

/// Order বজায় না রেখে O(1)-এ element remove করার উদাহরণ (যেমন active connections pool)
pub fn remove_unordered<T: PartialEq>(items: &mut Vec<T>, target: &T) -> bool {
    if let Some(pos) = items.iter().position(|x| x == target) {
        items.swap_remove(pos); // O(1) swap + pop!
        true
    } else {
        false
    }
}

/// In-place deduplication (প্রথমে sort করে dedup করলে O(n log n))
pub fn sort_and_dedup(nums: &mut Vec<i32>) {
    nums.sort_unstable(); // Primitive-এর জন্য sort_unstable দ্রুততর এবং extra memory নেয় না
    nums.dedup();         // পরপর সমান element গুলো সরায় O(n)
}

fn main() {
    // ১. Stack হিসেবে Vec ব্যবহার (LIFO: push & pop)
    let mut stack = Vec::new();
    stack.push(10);
    stack.push(20);
    stack.push(30);
    println!("Popped from stack: {:?}", stack.pop()); // Some(30)

    // ২. `remove` (O(n)) বনাম `swap_remove` (O(1))
    let mut tasks = vec!["T1", "T2", "T3", "T4"];
    tasks.remove(1); // "T2" সরিয়ে T3, T4-কে বামে সরাবে -> ["T1", "T3", "T4"]
    println!("After remove(1): {:?}", tasks);

    let mut pool = vec![101, 102, 103, 104];
    remove_unordered(&mut pool, &102); // 104 এসে 102-এর জায়গা নেবে -> [101, 104, 103]
    println!("After swap_remove(102): {:?}", pool);

    // ৩. `retain`: শুধুমাত্র শর্ত পূরণকারী element রেখে বাকিগুলো বাদ দেয় (Zero reallocation)
    let mut scores = vec![45, 88, 30, 92, 60];
    scores.retain(|&s| s >= 50);
    println!("Passing scores (>=50): {:?}", scores);

    // ৪. `drain`: নির্দিষ্ট range-এর elements বের করে আনে (capacity নষ্ট না করে)
    let mut queue = vec![1, 2, 3, 4, 5];
    let batch: Vec<i32> = queue.drain(0..2).collect();
    println!("Drained batch: {:?}, Remaining: {:?}", batch, queue);

    // ৫. `sort_unstable` এবং `dedup`
    let mut raw = vec![5, 2, 8, 2, 1, 5, 8];
    sort_and_dedup(&mut raw);
    println!("Sorted & deduped: {:?}", raw);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_swap_remove() {
        let mut v = vec![10, 20, 30, 40];
        assert!(remove_unordered(&mut v, &20));
        assert_eq!(v, vec![10, 40, 30]);
        assert!(!remove_unordered(&mut v, &99));
    }

    #[test]
    fn test_sort_and_dedup() {
        let mut v = vec![3, 1, 2, 3, 1];
        sort_and_dedup(&mut v);
        assert_eq!(v, vec![1, 2, 3]);
    }

    #[test]
    fn test_retain_and_drain() {
        let mut v = vec![1, 2, 3, 4, 5];
        v.retain(|x| x % 2 == 0);
        assert_eq!(v, vec![2, 4]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `sort()` vs `sort_unstable()`: `sort()` হলো Merge Sort variant (O(n) extra memory নেয় কিন্তু equal items-এর order রাখে)।
//    `sort_unstable()` হলো Pattern-defeating Quicksort (O(1) memory, সাধারণত দ্রুততর)। Integers-এর জন্য `sort_unstable()` ব্যবহার করুন।
// 2. Game engine বা connection manager-এ লুপ থেকে element delete করতে চাইলে `swap_remove` বা `retain` ব্যবহার করুন।
// 3. `v.extend_from_slice(&other)` এবং `v.append(&mut other)` দুটিই fast bulk-insertion মেথড।
