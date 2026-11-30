//! # Iterator Adapters (ইটারেটর অ্যাডাপ্টার ও কম্পোজেবল পাইপলাইন)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Data engineering, log parsing, pagination, এবং batching pipelines-এ
//!   Iterator Adapters (`take`, `skip`, `chain`, `flat_map`, `filter_map`, `peekable`,
//!   `take_while`, `chunks`) ব্যবহার করে declarative ও bug-free কোড লেখা যায়।
//!
//! Core Concepts:
//! - **Iterator Adapters** (যেমন `map`, `filter`, `take`, `flat_map`): নতুন একটি lazy Iterator
//!   তৈরি করে; কোনো consumer না চালানো পর্যন্ত কাজ শুরু করে না।
//! - **Consuming Adapters** (যেমন `collect`, `sum`, `count`, `any`, `all`, `find`):
//!   ইটারেটরকে drive করে চূড়ান্ত ফলাফল তৈরি করে।
//!
//! Time & Space Complexity:
//! - `O(N)` single-pass streaming; কোনো intermediate collection allocate হয় না।

/// Pagination ও Log Filtering Pipeline উদাহরণ:
/// `filter_map`, `flat_map`, `skip`, `take`, এবং `peekable` প্রদর্শনী।
pub fn extract_error_codes(log_lines: &[&str], page: usize, page_size: usize) -> Vec<u16> {
    log_lines
        .iter()
        // কেবল `ERR:` দিয়ে শুরু লাইনগুলো থেকে u16 code পার্স করে (`filter_map` = filter + map একসাথে!)
        .filter_map(|line| {
            line.strip_prefix("ERR:")
                .and_then(|rest| rest.trim().parse::<u16>().ok())
        })
        // Pagination: page শুরু 0 থেকে
        .skip(page * page_size)
        .take(page_size)
        .collect()
}

/// `flat_map` ব্যবহার করে nested batch থেকে একটি flat stream তৈরি করা
pub fn flatten_unique_tags<'a>(groups: &[&[&'a str]]) -> Vec<&'a str> {
    let mut tags: Vec<&'a str> = groups.iter().flat_map(|g| g.iter().copied()).collect();
    tags.sort_unstable();
    tags.dedup();
    tags
}

/// `peekable()` দিয়ে lookahead tokenization (পরের element না খেয়েই উঁকি দিয়ে দেখা)
pub fn group_consecutive_equals(nums: &[i32]) -> Vec<Vec<i32>> {
    let mut result = Vec::new();
    let mut iter = nums.iter().copied().peekable();

    while let Some(first) = iter.next() {
        let mut run = vec![first];
        // `peek()` পরের element-এর reference দেয় iterator-কে advance না করেই!
        while iter.peek() == Some(&first) {
            run.push(iter.next().unwrap());
        }
        result.push(run);
    }
    result
}

fn main() {
    let logs = ["INFO:ok", "ERR:500", "ERR:bad", "ERR:404", "ERR:503", "ERR:429"];
    println!("Page 0 (size 2): {:?}", extract_error_codes(&logs, 0, 2));
    println!("Page 1 (size 2): {:?}", extract_error_codes(&logs, 1, 2));

    let groups: &[&[&str]] = &[&["rust", "grpc"], &["grpc", "k8s"]];
    println!("Unique tags: {:?}", flatten_unique_tags(groups));

    println!("Consecutive groups: {:?}", group_consecutive_equals(&[1, 1, 2, 3, 3, 3, 1]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_map_pagination() {
        let logs = ["ERR:400", "WARN:x", "ERR:500", "ERR:502"];
        assert_eq!(extract_error_codes(&logs, 0, 2), vec![400, 500]);
        assert_eq!(extract_error_codes(&logs, 1, 2), vec![502]);
        assert_eq!(extract_error_codes(&logs, 2, 2), Vec::<u16>::new());
    }

    #[test]
    fn test_peekable_grouping() {
        assert_eq!(
            group_consecutive_equals(&[7, 7, 8, 7]),
            vec![vec![7, 7], vec![8], vec![7]]
        );
        assert!(group_consecutive_equals(&[]).is_empty());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `filter_map` vs `filter().map()`: যেখানে parsing বা `Option` unwrapping আছে, সেখানে
//    `.filter(|x| x.is_some()).map(|x| x.unwrap())` লেখা anti-pattern; সরাসরি `.filter_map(...)` লিখুন!
// 2. `take(n)` ও Infinite Iterators: `(0..).filter(|x| x % 2 == 0).take(5)` সম্পূর্ণ বৈধ
//    এবং নিরাপদ, কারণ `take(5)` ঠিক ৫টি item পাওয়ার পরপরই লুপ থামিয়ে দেয়।
